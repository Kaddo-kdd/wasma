// Equivalent 3-route commerce HTTP server for Node.js (WI-042).
// Uses Fastify when installed (`npm install fastify`), falling back to Node's native `http`
// server with identical JSON/routing semantics when running offline without node_modules.

import http from 'node:http';

const PORT = Number(process.env.PORT || 18084);
const HOST = process.env.HOST || '127.0.0.1';

function computeDiscount(subtotal, discount) {
  return (subtotal | 0) - (discount | 0);
}

function computeTax(amount, rate) {
  return Math.trunc((amount * rate) / 100);
}

function isVipEligible(orders, active) {
  return (orders | 0) >= 5 && Boolean(active);
}

let useFastify = false;
try {
  const { default: Fastify } = await import('fastify');
  useFastify = true;
  const app = Fastify({ logger: false });

  app.get('/healthz', async () => ({ status: 'ok', runtime: 'node-fastify' }));

  app.post('/discount', async (req, reply) => {
    const body = req.body;
    if (Array.isArray(body) && body.length === 2) {
      return { result: computeDiscount(body[0], body[1]) };
    }
    if (body && typeof body.subtotal === 'number' && typeof body.discount === 'number') {
      return { result: computeDiscount(body.subtotal, body.discount) };
    }
    reply.code(400);
    return { error: 'E_INVALID_ARGS' };
  });

  app.get('/tax/:amount', async (req, reply) => {
    const amount = Number(req.params.amount);
    const rate = Number(req.query.rate);
    if (!Number.isInteger(amount) || !Number.isInteger(rate)) {
      reply.code(400);
      return { error: 'E_INVALID_ARGS' };
    }
    return { result: computeTax(amount, rate) };
  });

  app.post('/vip', async (req, reply) => {
    const orders = Number(req.headers['x-orders']);
    const body = req.body;
    if (!Number.isInteger(orders) || !body || typeof body.active !== 'boolean') {
      reply.code(400);
      return { error: 'E_INVALID_ARGS' };
    }
    return { result: isVipEligible(orders, body.active) };
  });

  await app.listen({ port: PORT, host: HOST });
  console.error(JSON.stringify({ event: 'server_started', runtime: 'node-fastify', bind: `http://${HOST}:${PORT}` }));
} catch {
  // Offline fallback: Node.js built-in http module with identical contract.
  const server = http.createServer((req, res) => {
    const url = new URL(req.url || '/', `http://${HOST}:${PORT}`);
    if (req.method === 'GET' && url.pathname === '/healthz') {
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ status: 'ok', runtime: 'node-http' }));
      return;
    }
    if (req.method === 'GET' && url.pathname.startsWith('/tax/')) {
      const amount = Number(url.pathname.slice('/tax/'.length));
      const rate = Number(url.searchParams.get('rate'));
      if (!Number.isInteger(amount) || !Number.isInteger(rate)) {
        res.writeHead(400, { 'content-type': 'application/json' });
        res.end(JSON.stringify({ error: 'E_INVALID_ARGS' }));
        return;
      }
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ result: computeTax(amount, rate) }));
      return;
    }
    const chunks = [];
    req.on('data', (c) => chunks.push(c));
    req.on('end', () => {
      try {
        const body = JSON.parse(Buffer.concat(chunks).toString('utf8') || '{}');
        if (req.method === 'POST' && url.pathname === '/discount') {
          let result;
          if (Array.isArray(body) && body.length === 2) {
            result = computeDiscount(body[0], body[1]);
          } else if (typeof body.subtotal === 'number' && typeof body.discount === 'number') {
            result = computeDiscount(body.subtotal, body.discount);
          } else {
            res.writeHead(400, { 'content-type': 'application/json' });
            res.end(JSON.stringify({ error: 'E_INVALID_ARGS' }));
            return;
          }
          res.writeHead(200, { 'content-type': 'application/json' });
          res.end(JSON.stringify({ result }));
          return;
        }
        if (req.method === 'POST' && url.pathname === '/vip') {
          const orders = Number(req.headers['x-orders']);
          if (!Number.isInteger(orders) || typeof body.active !== 'boolean') {
            res.writeHead(400, { 'content-type': 'application/json' });
            res.end(JSON.stringify({ error: 'E_INVALID_ARGS' }));
            return;
          }
          res.writeHead(200, { 'content-type': 'application/json' });
          res.end(JSON.stringify({ result: isVipEligible(orders, body.active) }));
          return;
        }
        res.writeHead(404, { 'content-type': 'application/json' });
        res.end(JSON.stringify({ error: 'E_ROUTE_NOT_FOUND' }));
      } catch {
        res.writeHead(400, { 'content-type': 'application/json' });
        res.end(JSON.stringify({ error: 'E_INVALID_JSON' }));
      }
    });
  });
  server.listen(PORT, HOST, () => {
    console.error(JSON.stringify({ event: 'server_started', runtime: useFastify ? 'node-fastify' : 'node-http', bind: `http://${HOST}:${PORT}` }));
  });
}
