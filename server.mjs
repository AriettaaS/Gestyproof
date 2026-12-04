import { execFile } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { promisify } from 'node:util';
import { fileURLToPath } from 'node:url';

const run = promisify(execFile);
const binary = fileURLToPath(new URL(
  process.platform === 'win32' ? './dependency.exe' : './dependency',
  import.meta.url,
));
const page = await readFile(new URL('./index.html', import.meta.url));

createServer(async (request, response) => {
  const url = new URL(request.url, 'http://localhost');
  if (request.method === 'GET' && url.pathname === '/') {
    response.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
    response.end(page);
    return;
  }
  if (request.method !== 'GET' || url.pathname !== '/dependency') {
    response.writeHead(404).end();
    return;
  }
  const matrix = url.searchParams.get('matrix');
  const task = url.searchParams.get('task');
  const prerequisite = url.searchParams.get('prerequisite');
  if (!/^[01]{64}$/.test(matrix ?? '') || !/^[0-7]$/.test(task ?? '')
      || !/^[0-7]$/.test(prerequisite ?? '')) {
    response.writeHead(400).end();
    return;
  }
  try {
    const { stdout } = await run(binary, [matrix, task, prerequisite], { timeout: 3000 });
    const match = /^(accepted|self|duplicate|cycle) ([01]{64})$/.exec(stdout.trim());
    if (!match) throw new Error('Respuesta inválida del núcleo');
    response.writeHead(200, { 'Content-Type': 'application/json', 'Cache-Control': 'no-store' });
    response.end(JSON.stringify({ reason: match[1], matrix: match[2] }));
  } catch (error) {
    console.error(error.message);
    response.writeHead(503).end();
  }
}).listen(4173, '127.0.0.1', () => console.log('http://127.0.0.1:4173'));
