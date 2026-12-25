type QniWebModule = {
  circuit_library_clear: () => void
  circuit_library_delete: (id: string) => void
  circuit_library_list: () => string
  circuit_library_load: (id: string) => string
  circuit_library_rename: (id: string, name: string) => void
  circuit_library_save: (name: string, circuitJson: string) => string
  read_state_vector: () => Promise<ArrayLike<number>>
  read_bloch_vectors: () => Promise<ArrayLike<number>>
  read_amplitude_cell: (gateId: number, outcome: number) => Promise<ArrayLike<number>>
  read_density_matrix_cell: (gateId: number, row: number, col: number) => Promise<ArrayLike<number>>
  read_probability_distributions: () => Promise<ArrayLike<number>>
  read_measurement_outcomes: () => Promise<ArrayLike<number>>
  read_postselection_rates: () => Promise<ArrayLike<number>>
  start: (canvas: HTMLCanvasElement) => Promise<{ destroy: () => void }>
}

declare global {
  interface Window {
    __eguiError?: unknown
    wasmBindings?: QniWebModule
    __qniTrunkStarted?: boolean
    __qniTrunkInitError?: Error
    __eguiReady?: boolean
    __eguiReadStateVector?: () => unknown[] | Promise<unknown[]>
    __eguiReadBlochVectors?: () => Promise<number[]>
    __eguiReadProbabilityDistributions?: () => Promise<number[]>
    __eguiReadAmplitudeCell?: (gateId: number, outcome: number) => Promise<number[]>
    __eguiReadDensityMatrixCell?: (gateId: number, row: number, col: number) => Promise<number[]>
    __eguiReadMeasurementOutcomes?: () => Promise<number[]>
    __eguiReadPostselectionRates?: () => Promise<number[]>
    __qniToolbarFocusTarget?: 'toggle' | 'more' | 'none'
    __qniExecModeFocusRequested?: boolean
    __qniQiskitBackendUrl?: string
    __qniLastQiskitRequest?: unknown
    __qniLastQiskitResult?: unknown
    __qniRunQiskitBackend?: (payloadJson: string) => Promise<unknown>
    __qniCircuitLibraryClear?: () => void
    __qniCircuitLibraryDelete?: (id: string) => void
    __qniCircuitLibraryList?: () => string
    __qniCircuitLibraryLoad?: (id: string) => string
    __qniCircuitLibraryRename?: (id: string, name: string) => void
    __qniCircuitLibrarySave?: (name: string, circuitJson: string) => string
    __setExternalGpuStatus?: (json: string | unknown) => void
    __qniShowGpuError?: () => void
  }
}

type QniBackendError = Error & { qniHttpStatus?: number }

const bootstrapScriptUrl = (): string => {
  const script = Array.from(document.scripts).find((element) => element.src.endsWith('/bootstrap.js'))
  return script?.src ?? new URL('bootstrap.js', window.location.href).toString()
}

const wasmModulePath = new URL('qni-web.js', bootstrapScriptUrl()).toString()
const loadQniWeb = async (): Promise<QniWebModule> => import(wasmModulePath) as Promise<QniWebModule>

const waitForTrunkInit = async (): Promise<void> => {
  if (window.__qniTrunkStarted) return
  if (window.__qniTrunkInitError) throw window.__qniTrunkInitError
  const timeoutMs = 30_000
  await new Promise<void>((resolve, reject) => {
    const timeoutError = 'Error: Trunk wasm initialization did not finish'
    const cleanup = (): void => {
      clearTimeout(timer)
      window.removeEventListener('TrunkApplicationStarted', onStarted)
      window.removeEventListener('TrunkApplicationStartupFailed', onStartupFailed)
      window.removeEventListener('error', onError, true)
    }
    const onStarted = (): void => {
      cleanup()
      if (window.__eguiError === timeoutError) {
        window.__eguiError = undefined
        hideStatus()
      }
      resolve()
    }
    const onStartupFailed = (event: Event): void => {
      cleanup()
      const detailError = (event as CustomEvent<{ error?: unknown }>).detail?.error
      reject(detailError instanceof Error ? detailError : new Error(String(detailError ?? 'Trunk application startup failed')))
    }
    const onError = (event: ErrorEvent): void => {
      if (event.filename !== window.location.href && event.filename !== wasmModulePath) return
      cleanup()
      reject(event.error instanceof Error ? event.error : new Error(event.message))
    }
    const timer = setTimeout(() => {
      window.__eguiError = timeoutError
      showStatus(`Asset load failed. Try a hard reload (Ctrl+Shift+R).\n\nTrunk wasm initialization did not finish`, 'asset')
      window.removeEventListener('error', onError, true)
    }, timeoutMs)
    window.addEventListener('TrunkApplicationStarted', onStarted, { once: true })
    window.addEventListener('TrunkApplicationStartupFailed', onStartupFailed, { once: true })
    window.addEventListener('error', onError, true)
  })
}

const defaultQiskitBackendUrl = (): string => {
  if (window.location.port === '4174' && ['127.0.0.1', 'localhost'].includes(window.location.hostname)) {
    return 'http://127.0.0.1:4184/run'
  }
  return new URL('run', window.location.href).toString()
}

const qiskitBackendUrl = (): string => window.__qniQiskitBackendUrl ?? defaultQiskitBackendUrl()

const statusEl = document.getElementById('app-status')

const hideStatus = (): void => {
  if (!statusEl) {
    return
  }
  const dialog = statusEl.querySelector('dialog')
  if (dialog?.open) dialog.close()
  statusEl.hidden = true
  const announcement = document.getElementById('gpu-error-announcement')
  if (announcement) announcement.textContent = ''
  statusEl.classList.remove('plain-error')
  const assetError = statusEl.querySelector('#asset-error')
  if (assetError) assetError.setAttribute('hidden', '')
}

const showStatus = (message: string, kind: 'gpu' | 'asset' = 'gpu'): void => {
  if (!statusEl) {
    return
  }
  const announcement = document.getElementById('gpu-error-announcement')
  if (kind === 'asset') {
    statusEl.classList.add('plain-error')
    const assetError = statusEl.querySelector('#asset-error')
    if (assetError) {
      assetError.textContent = message
      assetError.removeAttribute('hidden')
    }
    statusEl.hidden = false
    if (announcement) announcement.textContent = 'Qni could not load. Try a hard reload.'
    return
  }
  statusEl.classList.remove('plain-error')
  const details = statusEl.querySelector('.raw')
  if (details) details.textContent = message
  statusEl.hidden = false
  if (announcement) announcement.textContent = 'No GPU access. Try opening Qni in a different browser.'
  window.__qniShowGpuError?.()
}

const formatStartupError = (err: unknown): string => {
  const detail = err instanceof Error ? err.message : String(err)
  return [
    'WebGPU initialization failed.',
    'This browser or environment could not provide a usable WebGPU adapter.',
    detail,
  ].join('\n\n')
}

const DEFAULT_STARTUP_WATCHDOG_MS = 15_000
const STARTUP_RETRY_KEY = 'qniStartupRetry'

const startupStage = (): unknown => Reflect.get(window, '__qniStartupStage')

let watchdogError: string | null = null

const readRetryMarker = (): string | null => {
  try {
    return sessionStorage.getItem(STARTUP_RETRY_KEY)
  } catch {
    return null
  }
}

const writeRetryMarker = (value: string | null): boolean => {
  try {
    if (value === null) {
      sessionStorage.removeItem(STARTUP_RETRY_KEY)
    } else {
      sessionStorage.setItem(STARTUP_RETRY_KEY, value)
    }
    return true
  } catch {
    return false
  }
}

const watchStartup = (): void => {
  const rawOverride = Reflect.get(window, '__qniStartupWatchdogMs')
  const timeout = typeof rawOverride === 'number' ? rawOverride : DEFAULT_STARTUP_WATCHDOG_MS
  setTimeout(() => {
    if (startupStage() === 'first-frame' || window.__eguiError) {
      return
    }
    const detail = `WebGPU initialization did not finish within ${timeout} ms (stage: ${String(startupStage() ?? 'not-started')})`
    console.error(detail)
    if (readRetryMarker() === null && writeRetryMarker(detail)) {
      location.reload()
      return
    }
    watchdogError = detail
    window.__eguiError = detail
    showStatus(formatStartupError(new Error(detail)))
  }, timeout)
}

const finishStartup = (): void => {
  if (watchdogError !== null && window.__eguiError === watchdogError) {
    window.__eguiError = undefined
  }
  watchdogError = null
  writeRetryMarker(null)
  hideStatus()
}

const run = async (): Promise<void> => {
  let moduleInitialized = false
  try {
    const loadedModule = await loadQniWeb()
    await waitForTrunkInit()
    const {
      circuit_library_clear,
      circuit_library_delete,
      circuit_library_list,
      circuit_library_load,
      circuit_library_rename,
      circuit_library_save,
      read_amplitude_cell,
      read_density_matrix_cell,
      read_bloch_vectors,
      read_probability_distributions,
      read_measurement_outcomes,
      read_postselection_rates,
      read_state_vector,
      start,
    } = window.wasmBindings ?? loadedModule
    moduleInitialized = true
    window.__eguiReadStateVector = async () => {
      try {
        return Array.from(await read_state_vector())
      } catch {
        return []
      }
    }
    window.__eguiReadBlochVectors = async () => {
      try {
        return Array.from(await read_bloch_vectors())
      } catch {
        return []
      }
    }
    window.__eguiReadPostselectionRates = async () => {
      try { return Array.from(await read_postselection_rates()) }
      catch { return [] }
    }
    window.__eguiReadMeasurementOutcomes = async () => {
      try {
        return Array.from(await read_measurement_outcomes())
      } catch {
        return []
      }
    }
    window.__eguiReadProbabilityDistributions = async () => {
      try {
        return Array.from(await read_probability_distributions())
      } catch {
        return []
      }
    }
    window.__eguiReadAmplitudeCell = async (gateId: number, outcome: number) => {
      try {
        return Array.from(await read_amplitude_cell(gateId, outcome))
      } catch {
        return []
      }
    }
    window.__eguiReadDensityMatrixCell = async (gateId: number, row: number, col: number) => {
      try {
        return Array.from(await read_density_matrix_cell(gateId, row, col))
      } catch {
        return []
      }
    }
    window.__qniCircuitLibraryClear = circuit_library_clear
    window.__qniCircuitLibraryDelete = circuit_library_delete
    window.__qniCircuitLibraryList = circuit_library_list
    window.__qniCircuitLibraryLoad = circuit_library_load
    window.__qniCircuitLibraryRename = circuit_library_rename
    window.__qniCircuitLibrarySave = circuit_library_save
    const canvas = document.getElementById('egui-canvas') as HTMLCanvasElement | null
    if (canvas) {
      canvas.tabIndex = 0
    }
    window.__qniExecModeFocusRequested = false
    window.__qniRunQiskitBackend = async (payloadJson: string): Promise<unknown> => {
      const payload = JSON.parse(payloadJson) as unknown
      window.__qniLastQiskitRequest = payload
      window.__qniLastQiskitResult = undefined
      const response = await fetch(qiskitBackendUrl(), {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(payload),
      })
      const body = await response.json().catch((): unknown => undefined)
      if (!response.ok) {
        const detail = typeof body === 'object' && body !== null && 'message' in body
          ? String((body as { message?: unknown }).message)
          : `HTTP ${response.status}`
        const error: QniBackendError = new Error(detail)
        error.qniHttpStatus = response.status
        throw error
      }
      window.__qniLastQiskitResult = body
      return body
    }
    document.addEventListener('keydown', (event) => {
      if ((statusEl && !statusEl.hidden) || event.key !== 'Tab' || event.shiftKey || event.defaultPrevented) {
        return
      }
      if (window.__qniToolbarFocusTarget === 'none') return
      window.__qniExecModeFocusRequested = true
      canvas?.focus()
      event.preventDefault()
    }, { capture: true })
    if (!canvas) throw new Error('canvas not found')
    const promise = start(canvas)
    watchStartup()
    promise
      .then(() => {
        finishStartup()
      })
      .catch((err) => {
        const message = formatStartupError(err)
        window.__eguiError = message
        showStatus(message)
        console.error(err)
      })
  } catch (err) {
    window.__eguiError = String(err)
    if (moduleInitialized) {
      const message = formatStartupError(err)
      window.__eguiError = message
      showStatus(message)
    } else {
      const detail = err instanceof Error ? err.message : String(err)
      showStatus(`Asset load failed. Try a hard reload (Ctrl+Shift+R).\n\n${detail}`, 'asset')
    }
    console.error(err)
  }
}

void run()

export {}
