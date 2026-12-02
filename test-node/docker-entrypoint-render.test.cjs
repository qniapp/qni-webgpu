const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')
const { execFileSync, spawn, spawnSync } = require('node:child_process')
const http = require('node:http')
const { once } = require('node:events')

const rootDir = path.join(__dirname, '..')

// docker-entrypoint.sh を外部コマンドのスタブ付きで実際に走らせ、
// 生成された設定を返す。nginx / curl / htpasswd とバックエンド起動は
// スタブに差し替えるため、ホストに GPU 実行環境は不要。
function renderServerConf(settings = {}) {
  const workDir = fs.mkdtempSync(path.join(os.tmpdir(), 'qni-entrypoint-'))
  const binDir = path.join(workDir, 'bin')
  const runtimeDir = path.join(workDir, 'runtime')
  fs.mkdirSync(binDir)
  for (const name of ['nginx', 'curl', 'htpasswd']) {
    fs.writeFileSync(path.join(binDir, name), '#!/bin/sh\nexit 0\n', { mode: 0o755 })
  }

  fs.writeFileSync(path.join(binDir, 'id'), '#!/bin/sh\nif [ "$1" = "-un" ]; then printf "%s\\n" "$TEST_PROCESS_USER"; else echo 1000; fi\n', { mode: 0o755 })
  const python = execFileSync('which', ['python3'], { encoding: 'utf8' }).trim()
  fs.writeFileSync(path.join(binDir, 'python3'), `#!/bin/sh\nif [ "$1" = "-m" ]; then exit 0; fi\nexec "${python}" "$@"\n`, { mode: 0o755 })

  execFileSync('bash', [path.join(rootDir, 'deploy', 'docker', 'docker-entrypoint.sh'), 'true'], {
    env: {
      PATH: `${binDir}:${process.env.PATH}`,
      QNI_RUNTIME_DIR: runtimeDir,
      QNI_NGINX_TEMPLATE: path.join(rootDir, 'deploy', 'docker', 'nginx.conf.template'),
      QNI_WEB_ROOT: path.join(workDir, 'dist'),
      TEST_PROCESS_USER: 'abci-user',
      ...settings,
    },
    stdio: 'pipe',
  })

  const server = fs.readFileSync(path.join(runtimeDir, 'server.conf'), 'utf8')
  return { server, runtimeDir, workDir }
}

test('generated nginx server config resolves the auth snippet include to a real file', (t) => {
  const { server, workDir } = renderServerConf()
  t.after(() => fs.rmSync(workDir, { recursive: true, force: true }))
  const includes = server
    .split('\n')
    .filter((line) => line.trim().startsWith('include '))
    .map((line) => line.trim().replace(/^include\s+/, '').replace(/;$/, ''))

  assert.deepEqual(
    includes.map((target) => target !== '' && fs.existsSync(target)),
    [true, true, true, true, true],
  )
})

for (const enabled of [undefined, 'false', 'true']) {
  test(`forwarded user guard generation with flag ${enabled}`, (t) => {
    const settings = enabled === undefined ? {} : { QNI_REQUIRE_FORWARDED_USER: enabled }
    const { runtimeDir, workDir } = renderServerConf(settings)
    t.after(() => fs.rmSync(workDir, { recursive: true, force: true }))
    const guard = fs.readFileSync(path.join(runtimeDir, 'qni-forwarded-user.conf'), 'utf8')
    const expected = 'if ($http_x_forwarded_user !~ "' + '\\\\A' +
      [...Buffer.from('abci-user')].map(byte => '\\\\x' + byte.toString(16).padStart(2, '0')).join('') +
      '\\\\z") { return 403; }\n'
    assert.equal(guard, enabled === 'true' ? expected : '')
  })
}

for (const username of ['abci-user', 'a";\\$.*(){}#', 'user$']) {
  test(`forwarded user guard safely encodes ${JSON.stringify(username)}`, (t) => {
    const { runtimeDir, workDir } = renderServerConf({
      QNI_REQUIRE_FORWARDED_USER: 'true', TEST_PROCESS_USER: username,
    })
    t.after(() => fs.rmSync(workDir, { recursive: true, force: true }))
    const guard = fs.readFileSync(path.join(runtimeDir, 'qni-forwarded-user.conf'), 'utf8')
    assert.match(guard, /^if \(\$http_x_forwarded_user !~ "\\\\A(?:\\\\x[0-9a-f]{2})+\\\\z"\) \{ return 403; \}\n$/)
  })
}

test('invalid forwarded user flag fails closed before starting services', () => {
  const result = spawnSync('bash', [path.join(rootDir, 'deploy/docker/docker-entrypoint.sh')], {
    encoding: 'utf8', env: { PATH: process.env.PATH, QNI_REQUIRE_FORWARDED_USER: 'yes' },
  })
  assert.deepEqual({ status: result.status, error: result.stderr.trim() }, {
    status: 1, error: 'QNI_REQUIRE_FORWARDED_USER must be true or false',
  })
})

const nginxBinary = fs.existsSync('/usr/sbin/nginx') ? '/usr/sbin/nginx' : 'nginx'
const nginxAvailable = spawnSync(nginxBinary, ['-v']).status === 0

async function listen(server) {
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  return server.address().port
}

for (const [enabled, username, basic] of [
  [false, 'abci-user', false], [true, 'abci-user', false],
  [true, 'a";\\$.*(){}#', false], [true, 'user$', false],
  [false, 'abci-user', true], [true, 'abci-user', true],
]) {
  test(`real nginx checks all routes: forwarded=${enabled}, user=${JSON.stringify(username)}, basic=${basic}`, { skip: !nginxAvailable }, async (t) => {
    const backend = http.createServer((_req, res) => res.end('backend'))
    const backendPort = await listen(backend)
    t.after(() => backend.close())
    const probe = http.createServer()
    const port = await listen(probe)
    await new Promise(resolve => probe.close(resolve))
    const authDir = fs.mkdtempSync(path.join(os.tmpdir(), 'qni-nginx-auth-'))
    t.after(() => fs.rmSync(authDir, { recursive: true, force: true }))
    const authFile = path.join(authDir, '.htpasswd')
    const hash = require('node:crypto').createHash('sha1').update('secret').digest('base64')
    fs.writeFileSync(authFile, `test:{SHA}${hash}\n`)
    const { workDir, runtimeDir } = renderServerConf({
      QNI_REQUIRE_FORWARDED_USER: String(enabled), QNI_HTTP_PORT: String(port),
      QNI_QISKIT_BACKEND_PORT: String(backendPort), TEST_PROCESS_USER: username,
      ...(basic ? { QNI_REQUIRE_BASIC_AUTH: 'true', QNI_AUTH_HTPASSWD_FILE: authFile } : {}),
    })
    t.after(() => fs.rmSync(workDir, { recursive: true, force: true }))
    fs.mkdirSync(path.join(workDir, 'dist'))
    fs.writeFileSync(path.join(workDir, 'dist/index.html'), 'app')
    const config = path.join(runtimeDir, 'nginx.conf')
    // Node's piped stdio uses sockets, which nginx cannot reopen as /dev/std*.
    for (const name of ['nginx.conf', 'server.conf']) {
      const file = path.join(runtimeDir, name)
      fs.writeFileSync(file, fs.readFileSync(file, 'utf8')
        .replaceAll('/dev/stderr', `${runtimeDir}/error.log`)
        .replaceAll('/dev/stdout', `${runtimeDir}/access.log`))
    }
    const validation = spawnSync(nginxBinary, ['-c', config, '-t'], { encoding: 'utf8' })
    if (validation.status !== 0) throw new Error(validation.stderr)
    const nginx = spawn(nginxBinary, ['-c', config, '-g', 'daemon off;'], { stdio: 'ignore' })
    t.after(async () => {
      nginx.kill('SIGTERM')
      await once(nginx, 'exit')
    })
    // Wait for the listener, not for a successful authenticated response.
    for (let attempt = 0; ; attempt++) {
      try { await fetch(`http://127.0.0.1:${port}/`); break } catch (error) {
        if (attempt === 100 || nginx.exitCode !== null) throw error
        await new Promise(resolve => setTimeout(resolve, 20))
      }
    }
    const routes = ['/', '/asset.js', '/health', '/run', '/node/host/8000/',
      '/node/host/8000/asset.js', '/node/host/8000/health', '/node/host/8000/run']
    for (const [label, headers, expected] of [
      ['matching', { 'X-Forwarded-User': username }, 200],
      ['mismatched', { 'X-Forwarded-User': 'other' }, enabled ? 403 : 200],
      ['missing', {}, enabled ? 403 : 200],
      ['empty', { 'X-Forwarded-User': '' }, enabled ? 403 : 200],
      ['case mismatch', { 'X-Forwarded-User': username.toUpperCase() }, enabled ? 403 : 200],
      ['suffix', { 'X-Forwarded-User': `${username}-extra` }, enabled ? 403 : 200],
      ['duplicate', [['X-Forwarded-User', username], ['X-Forwarded-User', 'other']], enabled ? 403 : 200],
    ]) {
      await t.test(label, async () => {
        const statuses = await Promise.all(routes.map(async route => {
          const requestHeaders = new Headers(headers)
          if (basic) requestHeaders.set('Authorization', 'Basic ' + Buffer.from('test:secret').toString('base64'))
          const response = await fetch(`http://127.0.0.1:${port}${route}`, { headers: requestHeaders })
          await response.text()
          return response.status
        }))
        assert.deepEqual(statuses, routes.map(() => expected))
      })
    }
    if (basic) {
      await t.test('matching forwarded user does not bypass Basic auth; health stays public to Basic auth', async () => {
        const statuses = await Promise.all(routes.map(async route => {
          const response = await fetch(`http://127.0.0.1:${port}${route}`, {
            headers: { 'X-Forwarded-User': username },
          })
          await response.text()
          return response.status
        }))
        assert.deepEqual(statuses, routes.map(route => route.endsWith('/health') ? 200 : 401))
      })
    }
  })
}
