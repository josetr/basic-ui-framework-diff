import { cpSync } from 'node:fs';

cpSync('node_modules/@lynx-js/web-core/dist/client_prod/static', 'dist/static', { recursive: true });
cpSync('static', 'dist', { recursive: true });
