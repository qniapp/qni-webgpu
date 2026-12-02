const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs/promises')
const path = require('node:path')

const rootDir = path.join(__dirname, '..')

test('ABCI Open OnDemand app launches the GPU-only Singularity image through the node proxy', async () => {
  const required = [
    'manifest.yml',
    'form.yml',
    'submit.yml.erb',
    'template/before.sh.erb',
    'template/script.sh.erb',
    'template/after.sh',
    'view.html.erb',
  ]
  const files = await Promise.all(required.map(async (name) => {
    const filePath = path.join(rootDir, 'deploy', 'abci_ood', name)
    return [name, await fs.readFile(filePath, 'utf8')]
  }))
  const content = Object.fromEntries(files)

  assert.deepEqual({
    declaresBatchConnectRole: /role: batch_connect/.test(content['manifest.yml']),
    exposesImagePath: /singularity_image:/.test(content['form.yml']),
    exposesAuthMode: /auth_mode:/.test(content['form.yml']),
    usesAbciGroup: /<%= abci_group %>/.test(content['submit.yml.erb']),
    shellEscapesErbValues: /Shellwords\.escape\(context\.singularity_image\.to_s\)/.test(content['template/script.sh.erb']),
    avoidsRubyInspectShellQuoting: !/\.inspect/.test(content['template/script.sh.erb']),
    findsRuntimePort: /port=\$\(find_port\)/.test(content['template/before.sh.erb']),
    findsBackendPort: /backend_port=\$\(find_port\)/.test(content['template/before.sh.erb']),
    avoidsFrontendBackendPortCollision: /candidate != frontend_port/.test(content['template/before.sh.erb']),
    forcesGpuRunner: /SINGULARITYENV_QNI_QISKIT_RUNNER="qiskit-gpu"/.test(content['template/script.sh.erb']),
    passesRuntimePortToSingularity: /SINGULARITYENV_QNI_HTTP_PORT="\$\{port\}"/.test(content['template/script.sh.erb']),
    passesBackendPortToSingularity: /SINGULARITYENV_QNI_QISKIT_BACKEND_PORT="\$\{backend_port\}"/.test(content['template/script.sh.erb']),
    usesWritableRuntimeDir: /SINGULARITYENV_QNI_RUNTIME_DIR="\$\{runtime_dir\}"/.test(content['template/script.sh.erb']),
    passesAuthPasswordByFile: /SINGULARITYENV_QNI_AUTH_PASSWORD_FILE="\$\{auth_password_file\}"/.test(content['template/script.sh.erb']),
    copiesHtpasswdIntoBoundRuntimeDir: /cp "\$\{QNI_HTPASSWD_SOURCE\}" "\$\{QNI_HTPASSWD\}"/.test(content['template/script.sh.erb']),
    bindsRuntimeDir: /--bind "\$\{runtime_dir\}:\$\{runtime_dir\}"/.test(content['template/script.sh.erb']),
    launchesWithNvidiaGpu: /singularity run --nv/.test(content['template/script.sh.erb']),
    waitsForPort: /wait_until_port_used "\$\{host\}:\$\{port\}"/.test(content['template/after.sh']),
    linksThroughNodeProxy: /href="\/node\/<%= host %>\/<%= port %>\/"/.test(content['view.html.erb']),
  }, {
    declaresBatchConnectRole: true,
    exposesImagePath: true,
    exposesAuthMode: true,
    usesAbciGroup: true,
    shellEscapesErbValues: true,
    avoidsRubyInspectShellQuoting: true,
    findsRuntimePort: true,
    findsBackendPort: true,
    avoidsFrontendBackendPortCollision: true,
    forcesGpuRunner: true,
    passesRuntimePortToSingularity: true,
    passesBackendPortToSingularity: true,
    usesWritableRuntimeDir: true,
    passesAuthPasswordByFile: true,
    copiesHtpasswdIntoBoundRuntimeDir: true,
    bindsRuntimeDir: true,
    launchesWithNvidiaGpu: true,
    waitsForPort: true,
    linksThroughNodeProxy: true,
  })
})

test('ABCI Open OnDemand connection view does not depend on job context', async () => {
  const view = await fs.readFile(path.join(rootDir, 'deploy', 'abci_ood', 'view.html.erb'), 'utf8')

  assert.doesNotMatch(view, /context\./)
})

test('OOD form defaults to forwarded user authentication', async () => {
  const form = await fs.readFile(path.join(rootDir, 'deploy/abci_ood/form.yml'), 'utf8')
  assert.match(form, /auth_mode:[\s\S]*\["OOD forwarded user \(ABCI-Q\)", "forwarded_user"\][\s\S]*value: "forwarded_user"/)
})

for (const runtime of ['SINGULARITY', 'APPTAINER']) {
  test(`${runtime} enables forwarded user checks only in the new OOD mode`, async () => {
    const script = await fs.readFile(path.join(rootDir, 'deploy/abci_ood/template/script.sh.erb'), 'utf8')
    assert.ok(script.includes(`export ${runtime}ENV_QNI_REQUIRE_FORWARDED_USER="<%= auth_mode == "forwarded_user" ? "true" : "false" %>"`))
  })
}

// Render the ERB when Ruby is available; the static contract above also runs on
// hosts without Ruby. Execute the rendered script with only Singularity stubbed.
const { spawnSync } = require('node:child_process')
const rubyAvailable = spawnSync('ruby', ['--version']).status === 0
for (const mode of ['forwarded_user', 'disabled', 'password', 'htpasswd_file']) {
  test(`rendered OOD ${mode} mode exports the expected authentication settings`, { skip: !rubyAvailable }, async (t) => {
    const os = require('node:os')
    const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'qni-ood-'))
    t.after(() => fs.rm(dir, { recursive: true, force: true }))
    await fs.writeFile(path.join(dir, 'image.sif'), '')
    await fs.writeFile(path.join(dir, 'source.htpasswd'), 'test:hash\n')
    await fs.writeFile(path.join(dir, 'singularity'), '#!/bin/sh\nenv | sort\n', { mode: 0o755 })
    const render = spawnSync('ruby', ['-rerb', '-rostruct', '-rpathname', '-e', `
context = OpenStruct.new(modules: '', singularity_image: ARGV[1] + '/image.sif', auth_mode: ARGV[2], auth_username: 'test', auth_password: 'secret', auth_htpasswd_file: ARGV[1] + '/source.htpasswd')
session = OpenStruct.new(staged_root: Pathname.new(ARGV[1]))
puts ERB.new(File.read(ARGV[0]), trim_mode: '-').result(binding)
`, path.join(rootDir, 'deploy/abci_ood/template/script.sh.erb'), dir, mode], { encoding: 'utf8' })
    if (render.status !== 0) throw new Error(render.stderr)
    const run = spawnSync('bash', ['-c', render.stdout], {
      encoding: 'utf8', env: { PATH: `${dir}:${process.env.PATH}`, HOME: dir, port: '8000', backend_port: '4184' },
    })
    if (run.status !== 0) throw new Error(run.stderr)
    const env = Object.fromEntries(run.stdout.split('\n').map(line => line.split(/=(.*)/s).slice(0, 2)))
    assert.deepEqual(['SINGULARITY', 'APPTAINER'].map(runtime => ({
      forwarded: env[`${runtime}ENV_QNI_REQUIRE_FORWARDED_USER`],
      basic: env[`${runtime}ENV_QNI_REQUIRE_BASIC_AUTH`],
      username: env[`${runtime}ENV_QNI_AUTH_USERNAME`],
      passwordFile: env[`${runtime}ENV_QNI_AUTH_PASSWORD_FILE`],
      htpasswd: env[`${runtime}ENV_QNI_AUTH_HTPASSWD_FILE`],
    })), ['SINGULARITY', 'APPTAINER'].map(() => ({
      forwarded: String(mode === 'forwarded_user'),
      basic: String(['password', 'htpasswd_file'].includes(mode)),
      username: mode === 'password' ? 'test' : undefined,
      passwordFile: mode === 'password' ? `${dir}/qni-runtime/qni-auth-password` : undefined,
      htpasswd: mode === 'htpasswd_file' ? `${dir}/qni-runtime/qni-auth.htpasswd` : undefined,
    })))
  })
}

test('Apptainer definition builds the same production service contract', async () => {
  const def = await fs.readFile(path.join(rootDir, 'deploy', 'apptainer', 'qni-webgpu.def'), 'utf8')

  assert.deepEqual({
    usesCudaBase: /From: nvcr\.io\/nvidia\/cuquantum-appliance:25\.11-cuda12\.9\.1-devel-ubuntu24\.04-x86_64/.test(def),
    usesBashPostSection: /%post -c \/bin\/bash/.test(def),
    pinsQiskitAerTag: /git clone --depth 1 -b 0\.17\.2/.test(def),
    buildsRelativeWebAssets: /trunk build --release --public-url \.\//.test(def),
    installsEntrypoint: /cp deploy\/docker\/docker-entrypoint\.sh \/usr\/local\/bin\/qni-webgpu-entrypoint/.test(def),
    runscriptUsesEntrypoint: /%runscript[\s\S]*exec \/usr\/local\/bin\/qni-webgpu-entrypoint/.test(def),
    locksGpuRunnerInEnvironment: /export QNI_QISKIT_ALLOWED_RUNNERS=qiskit-gpu/.test(def),
  }, {
    usesCudaBase: true,
    usesBashPostSection: true,
    pinsQiskitAerTag: true,
    buildsRelativeWebAssets: true,
    installsEntrypoint: true,
    runscriptUsesEntrypoint: true,
    locksGpuRunnerInEnvironment: true,
  })
})
