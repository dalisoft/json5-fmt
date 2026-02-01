export interface FormatOptions {
  parserMode?: 'json' | 'jsonc' | 'json5' | 'jsona'
  printWidth?: number
  tabWidth?: number
  useTabs?: boolean
  trailingComma?: 'none' | 'es5' | 'all'
  bracketSpacing?: boolean
  endOfLine?: 'lf' | 'crlf' | 'auto'
}

/**
 * Format JSON/JSON5/JSONC/JSONA source code
 * @param input - The source code to format
 * @param options - Formatting options
 * @returns The formatted source code
 */
export function formatSync(input: string, options?: FormatOptions): string

/**
 * Check if source code is already formatted
 * @param input - The source code to check
 * @param options - Formatting options
 * @returns true if the code is already formatted, false otherwise
 */
export function checkSync(input: string, options?: FormatOptions): boolean

/**
 * Format strict JSON
 * @param input - The JSON source code to format
 * @returns The formatted JSON
 */
export function formatJson(input: string): string

/**
 * Format JSONC (JSON with Comments)
 * @param input - The JSONC source code to format
 * @returns The formatted JSONC
 */
export function formatJsonc(input: string): string

/**
 * Format JSON5
 * @param input - The JSON5 source code to format
 * @returns The formatted JSON5
 */
export function formatJson5(input: string): string

/**
 * Format JSONA (JSON5 + Annotations)
 * @param input - The JSONA source code to format
 * @returns The formatted JSONA
 */
export function formatJsona(input: string): string
