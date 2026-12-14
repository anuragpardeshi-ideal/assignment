#!/usr/bin/env python3
"""Exercise all 11 assessment steps against a fresh development API."""
import argparse
import json
import urllib.request
import urllib.error

parser = argparse.ArgumentParser()
parser.add_argument('--base-url', default='http://127.0.0.1:18080')
args = parser.parse_args()

def request(method, path, body=None, token=None, expected=200):
    headers = {'Content-Type': 'application/json'}
    if token:
        headers['Authorization'] = f'Bearer {token}'
    req = urllib.request.Request(args.base_url + path, data=json.dumps(body).encode() if body is not None else None, headers=headers, method=method)
    try:
        response = urllib.request.urlopen(req, timeout=30)
    except urllib.error.HTTPError as error:
        response = error
    data = json.load(response)
    assert response.status == expected, (method, path, response.status, data)
    return data

def login(email, password):
    challenge = request('POST', '/auth/login', {'email': email, 'password': password})
    assert 'access_token' not in challenge and 'login_challenge_id' in challenge
    challenge_id = challenge['login_challenge_id']
    mail = request('GET', f'/dev/email-logs/latest?login_challenge_id={challenge_id}')
    result = request('POST', '/auth/verify-2fa', {'login_challenge_id': challenge_id, 'code': mail['code']})
    return result['access_token']

users = request('POST', '/seed/users', {})['users']
assert len(users) == 2
james = next(user for user in users if user['name'] == 'James Bond')
admin = login('admin@example.com', 'AdminDemo!2026')
assert request('GET', '/tasks', token=admin)['tasks'] == [], 'Use a fresh database. This script never deletes existing tasks.'
print('PASS: users seeded; Admin completed two-factor login without early JWT issuance')
ids = [request('POST', '/tasks', {'title': f'Assessment task {index}', 'description': 'Created by the acceptance script.', 'priority': ['high','medium','low','medium','low'][index-1]}, admin, 201)['id'] for index in range(1, 6)]
request('POST', '/tasks/assign', {'task_ids': ids[:3], 'assignee_id': james['id']}, admin)
print('PASS: Admin created exactly five tasks and assigned exactly three to James Bond')
staff = login('jamesbond@example.com', 'BondDemo!2026')
request('POST', '/tasks', {'title': 'Forbidden task'}, staff, 403)
assert len(request('GET', '/tasks', token=admin)['tasks']) == 5
first = request('GET', '/tasks/view-my-tasks', token=staff)
assert first['summary']['total_assigned_tasks'] == 3 and first['cache']['hit'] is False
assert first['user'] == {'email': 'jamesbond@example.com', 'role': 'staff'}
assert [task['priority'] for task in first['tasks']] == ['high', 'medium', 'low']
assert all(task['status'] == 'todo' and task['assigned_to'] == 'jamesbond@example.com' for task in first['tasks'])
assert {task['id'] for task in first['tasks']} == set(ids[:3])
second = request('GET', '/tasks/view-my-tasks', token=staff)
assert second['total'] == 3 and second['cache']['hit'] is True
print('PASS: James completed 2FA; create returned 403; exactly three assigned tasks; repeat cache.hit=true')
print('All API acceptance checks passed. The Playwright suite verifies the frontend step.')
print('Final James Bond response:')
print(json.dumps(first, indent=2))
