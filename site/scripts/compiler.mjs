import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const binary = process.platform === 'win32' ? 'linguini.exe' : 'linguini';
const workspaceCompiler = fileURLToPath(new URL(`../../target/debug/${binary}`, import.meta.url));

/**
 * Keep relative executable paths stable when generation changes directory.
 * @param {string} command
 */
function executable(command) {
  return /[/\\]/.test(command) ? resolve(command) : command;
}

export const compilerCommand = executable(process.env.LINGUINI_COMMAND || workspaceCompiler);
export const testCompilerCommand = executable(process.env.LINGUINI_TEST_COMPILER || compilerCommand);

/** @param {string[]} args @param {import('node:child_process').SpawnSyncOptions} options */
export function runCompiler(args, options) {
  const result = spawnSync(compilerCommand, args, { ...options, encoding: 'utf8' });
  if (result.error && 'code' in result.error && result.error.code === 'ENOENT') {
    throw new Error(
      `Cannot find ${compilerCommand}. Set LINGUINI_COMMAND to the matching CLI or build it from the repository root with cargo build --locked -p linguini-cli.`,
      { cause: result.error }
    );
  }
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(result.stderr || `Linguini exited with status ${result.status}`);
  return result;
}
