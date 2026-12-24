const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs/promises')
const path = require('node:path')

const rootDir = path.join(__dirname, '..')

test('ABCI smoke script verifies production runner constraints without enabling mock fallback', async () => {
  const smokeScript = await fs.readFile(path.join(rootDir, 'scripts', 'smoke-abci-container.sh'), 'utf8')

  assert.deepEqual({
    runsContainerWithGpuArgs: /DOCKER_GPU_ARGS/.test(smokeScript),
    validatesSkipFlag: /validate_bool QNI_SMOKE_RUN_GPU/.test(smokeScript),
    honorsEmptyGpuArgsOverride: /QNI_SMOKE_DOCKER_GPU_ARGS\+x/.test(smokeScript),
    checksHealthRunnerSet: /defaultRunner'\) != 'qiskit-gpu'/.test(smokeScript),
    requiresBasicAuth: /QNI_REQUIRE_BASIC_AUTH=true/.test(smokeScript),
    assertsNoAuthRejected: /expected unauthenticated \/run to return 401/.test(smokeScript),
    assertsMockRejected: /expected production container to reject mock runner/.test(smokeScript),
    runsGpuWhenEnabled: /RUN_GPU_CHECK/.test(smokeScript) && /runner'\) != 'qiskit-gpu'/.test(smokeScript),
    doesNotSetCpuDevRunner: !/qiskit-cpu-dev/.test(smokeScript),
  }, {
    runsContainerWithGpuArgs: true,
    validatesSkipFlag: true,
    honorsEmptyGpuArgsOverride: true,
    checksHealthRunnerSet: true,
    requiresBasicAuth: true,
    assertsNoAuthRejected: true,
    assertsMockRejected: true,
    runsGpuWhenEnabled: true,
    doesNotSetCpuDevRunner: true,
  })
})
