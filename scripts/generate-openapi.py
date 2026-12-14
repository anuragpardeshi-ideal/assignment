#!/usr/bin/env python3
"""Regenerate the importable contract alongside the HTML guide."""
import json
from pathlib import Path

def obj(properties, required=None):
    return {'type': 'object', 'properties': properties, 'required': list(properties) if required is None else required, 'additionalProperties': False}
def ref(name):
    return {'$ref': f'#/components/schemas/{name}'}
def array(schema):
    return {'type': 'array', 'items': schema}
def string(**kw):
    return {'type': 'string', **kw}
uuid = string(format='uuid')
integer = {'type': 'integer', 'format': 'int64'}
schemas = {
    'Error': obj({'error': obj({'code': string(), 'message': string()})}),
    'User': obj({'id': uuid, 'name': string(), 'full_name': string(), 'email': string(format='email'), 'role': string(enum=['admin', 'staff']), 'created_at': integer, 'updated_at': integer}),
    'Task': obj({'id': uuid, 'title': string(), 'description': string(), 'created_by': uuid, 'created_by_id': uuid, 'assigned_to': {'type': ['string', 'null']}, 'assigned_to_id': {'type': ['string', 'null'], 'format': 'uuid'}, 'status': string(enum=['todo', 'in_progress', 'done']), 'priority': string(enum=['high', 'medium', 'low']), 'created_at': integer, 'updated_at': integer}),
    'LoginRequest': obj({'email': string(format='email', maxLength=254), 'password': string(format='password', maxLength=1024)}),
    'LoginResponse': obj({'login_challenge_id': uuid, 'expires_in': {'type': 'integer', 'const': 300}}),
    'VerifyRequest': obj({'login_challenge_id': uuid, 'code': string(pattern='^[0-9]{6}$')}),
    'SkipVerificationRequest': obj({'login_challenge_id': uuid}),
    'TokenResponse': obj({'access_token': string(), 'token_type': string(const='Bearer'), 'expires_in': {'type': 'integer', 'const': 900}, 'user': ref('User')}),
    'DevEmail': obj({'login_challenge_id': uuid, 'to': string(format='email'), 'code': string()}),
    'CreateTaskRequest': obj({'title': string(minLength=1, maxLength=200), 'description': string(maxLength=2000), 'priority': string(enum=['high', 'medium', 'low'])}, ['title']),
    'AssignRequest': obj({'task_ids': {'type': 'array', 'items': uuid, 'minItems': 1, 'maxItems': 100, 'uniqueItems': True}, 'assignee_id': uuid}),
    'MyTasksResponse': obj({'user': obj({'email': string(format='email'), 'role': string(enum=['admin', 'staff'])}), 'tasks': array(ref('Task')), 'summary': obj({'total_assigned_tasks': {'type': 'integer'}}), 'total': {'type': 'integer'}, 'cache': obj({'hit': {'type': 'boolean'}})}),
    'TaskList': obj({'tasks': array(ref('Task'))}),
    'UserList': obj({'users': array(ref('User'))}),
    'Message': obj({'message': string()}),
    'Health': obj({'status': string(const='ok')}),
}
paths = {}
def route(path, method, summary, response, body=None, auth=True, status=200, description=''):
    responses = {str(status): {'description': 'Success', 'content': {'application/json': {'schema': ref(response)}}}}
    for code, label in [(400, 'Invalid input'), (401, 'Unauthorized'), (403, 'Forbidden'), (404, 'Not found'), (429, 'Rate limit'), (500, 'Internal failure'), (503, 'Service unavailable')]:
        responses[str(code)] = {'description': label, 'content': {'application/json': {'schema': ref('Error')}}}
    operation = {'summary': summary, 'description': description, 'operationId': method + path.replace('/', '_').replace('-', '_'), 'security': [{'bearerAuth': []}] if auth else [], 'responses': responses}
    if body:
        operation['requestBody'] = {'required': True, 'content': {'application/json': {'schema': ref(body)}}}
    paths.setdefault(path, {})[method] = operation
    return operation
route('/health', 'get', 'Process liveness', 'Health', auth=False)
route('/seed/users', 'post', 'Create development users idempotently', 'UserList', auth=False, description='Registered only in development. Existing accounts and tasks are preserved.')
route('/auth/login', 'post', 'Begin email verification; no JWT yet', 'LoginResponse', 'LoginRequest', auth=False)
route('/auth/verify-2fa', 'post', 'Consume verification challenge and receive JWT', 'TokenResponse', 'VerifyRequest', auth=False)
route('/dev/auth/skip-2fa', 'post', 'Skip email code after password login in local development only', 'TokenResponse', 'SkipVerificationRequest', auth=False, description='Absent outside development. Consumes an unexpired, unused login challenge exactly once.')
mail = route('/dev/email-logs/latest', 'get', 'Read matching development email', 'DevEmail', auth=False, description='Registered only in development. Messages expire after five minutes.')
mail['parameters'] = [{'name': 'login_challenge_id', 'in': 'query', 'required': True, 'schema': uuid}]
route('/tasks', 'post', 'Create a task (admin only)', 'Task', 'CreateTaskRequest', status=201)
route('/tasks', 'get', 'List tasks (admin only)', 'TaskList')
route('/tasks/assign', 'post', 'Assign tasks atomically (admin only)', 'Message', 'AssignRequest')
route('/tasks/view-my-tasks', 'get', 'Read authenticated user tasks with cache metadata', 'MyTasksResponse')
route('/users', 'get', 'List staff users (admin only)', 'UserList')['parameters'] = [{'name': 'role', 'in': 'query', 'required': False, 'schema': string(enum=['staff']), 'description': 'Endpoint always returns staff.'}]
doc = {'openapi': '3.1.0', 'info': {'title': 'Taskflow API', 'version': '1.0.0', 'description': 'Rust assessment API. Admin and staff authentication requires an email verification challenge.'}, 'servers': [{'url': 'http://localhost:8080'}], 'components': {'securitySchemes': {'bearerAuth': {'type': 'http', 'scheme': 'bearer', 'bearerFormat': 'JWT'}}, 'schemas': schemas}, 'paths': paths}
(Path(__file__).resolve().parent.parent / 'docs/openapi.json').write_text(json.dumps(doc, indent=2) + '\n')
