#!/usr/bin/env python3
"""Run the real API with isolated data; never reset a developer's database."""
import os
from pathlib import Path
import secrets
import signal
import subprocess
import tempfile

root = Path(__file__).resolve().parent.parent
with tempfile.TemporaryDirectory(prefix='taskflow-tests-') as directory:
    env = dict(os.environ)
    env.update(APP_ENV='development', DATABASE_URL=f'sqlite://{directory}/test.db',
               JWT_SECRET=secrets.token_hex(32), OTP_SECRET=secrets.token_hex(32),
               SEED_ADMIN_PASSWORD='AdminDemo!2026', SEED_STAFF_PASSWORD='BondDemo!2026',
               BIND_ADDRESS=f'127.0.0.1:{env.get("TEST_API_PORT", "8081")}',
               FRONTEND_ORIGIN='http://localhost:5174')
    cargo = str(Path.home() / '.cargo/bin/cargo')
    process = subprocess.Popen([cargo, 'run', '--locked', '--manifest-path', str(root / 'backend/Cargo.toml')], cwd=root, env=env)
    def stop(*_):
        process.terminate()
    signal.signal(signal.SIGTERM, stop)
    signal.signal(signal.SIGINT, stop)
    try:
        raise SystemExit(process.wait())
    finally:
        if process.poll() is None:
            process.terminate()
            process.wait(timeout=15)
