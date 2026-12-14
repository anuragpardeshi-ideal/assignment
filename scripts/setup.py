#!/usr/bin/env python3
"""Create local configuration without overwriting an existing environment."""
from pathlib import Path
import secrets
root = Path(__file__).resolve().parent.parent
(root / '.data').mkdir(exist_ok=True)
config = root / '.env'
if not config.exists():
    template = (root / '.env.example').read_text()
    template = template.replace('JWT_SECRET=\n', f'JWT_SECRET={secrets.token_hex(32)}\n')
    template = template.replace('OTP_SECRET=\n', f'OTP_SECRET={secrets.token_hex(32)}\n')
    config.write_text(template)
    config.chmod(0o600)
    print('Created .env with generated secrets and local demo credentials.')
else:
    print('Keeping existing .env.')
