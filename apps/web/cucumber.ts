type CucumberProfile = {
  paths: string[]
  requireModule: string[]
  require: string[]
  failFast: boolean
  retry: number
  parallel?: number
}

const defaultProfile: CucumberProfile = {
  paths: ['features/**/*.feature.md'],
  requireModule: ['ts-node/register'],
  require: [
    'features/support/bootstrap.ts',
    'features/step_definitions/**/*.ts',
  ],
  failFast: true,
  retry: 1,
  parallel: process.env.CI ? 2 : undefined,
}

module.exports = defaultProfile
