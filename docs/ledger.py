from __future__ import annotations
import json, os, time, uuid
from pathlib import Path
from .blake3 import hexdigest
from .corpus import QUESTIONS

GENESIS = '0' * 64
VALID_STATUS = {'ANSWERED', 'SKIPPED'}


def canonical(obj: dict) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(',', ':'), ensure_ascii=False).encode('utf-8')


def corpus_digest() -> str:
    return hexdigest(canonical({'corpus_id': 'PENGUIN-49', 'version': '1.0.0', 'questions': list(QUESTIONS)}))


def _lock(fd: int):
    try:
        import fcntl
        fcntl.flock(fd, fcntl.LOCK_EX)
    except ImportError:
        # Windows fallback: exclusive-create lock file is handled by caller limitation.
        pass


def append_event(path: Path, payload: dict) -> dict:
    path.parent.mkdir(parents=True, exist_ok=True)
    fd = os.open(path, os.O_CREAT | os.O_RDWR | os.O_APPEND, 0o600)
    try:
        _lock(fd)
        chunks = []
        while True:
            part = os.read(fd, 1024 * 1024)
            if not part:
                break
            chunks.append(part)
        raw = b''.join(chunks)
        if raw and not raw.endswith(b'\n'):
            raise ValueError('existing ledger has a torn final record; refusing append')
        previous = GENESIS
        seq = 1
        if raw:
            for line in raw.splitlines():
                event = json.loads(line)
                if event.get('previous_hash') != previous or event.get('sequence') != seq:
                    raise ValueError('existing ledger failed chain/sequence validation; refusing append')
                body = {k: v for k, v in event.items() if k != 'event_hash'}
                expected = hexdigest(bytes.fromhex(previous) + canonical(body))
                if event.get('event_hash') != expected:
                    raise ValueError('existing ledger event hash mismatch; refusing append')
                previous = expected; seq += 1
        body = {'schema': 'penguin49.event/1.0', 'sequence': seq,
                'event_id': str(uuid.uuid4()), 'timestamp_utc': time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()),
                'previous_hash': previous, **payload}
        event_hash = hexdigest(bytes.fromhex(previous) + canonical(body))
        event = {**body, 'event_hash': event_hash}
        record = canonical(event) + b'\n'
        view = memoryview(record)
        while view:
            written = os.write(fd, view)
            if written <= 0:
                raise OSError('short write while appending ledger event')
            view = view[written:]
        os.fsync(fd)
        try:
            dfd = os.open(path.parent, os.O_RDONLY); os.fsync(dfd); os.close(dfd)
        except OSError:
            pass
        return event
    finally:
        os.close(fd)


def verify(path: Path) -> tuple[bool, str, int]:
    if not path.exists(): return False, 'ledger does not exist', 0
    previous = GENESIS; expected_seq = 1
    try:
        with path.open('rb') as f:
            for line_no, line in enumerate(f, 1):
                if not line.endswith(b'\n'): return False, f'torn final record at line {line_no}', line_no - 1
                event = json.loads(line)
                if event.get('sequence') != expected_seq: return False, f'sequence mismatch at line {line_no}', line_no - 1
                if event.get('previous_hash') != previous: return False, f'previous hash mismatch at line {line_no}', line_no - 1
                body = {k: v for k, v in event.items() if k != 'event_hash'}
                actual = hexdigest(bytes.fromhex(previous) + canonical(body))
                if event.get('event_hash') != actual: return False, f'event hash mismatch at line {line_no}', line_no - 1
                previous = actual; expected_seq += 1
        return True, previous, expected_seq - 1
    except Exception as exc:
        return False, f'parse/verification error: {exc}', expected_seq - 1


def collect(ledger: Path) -> None:
    print('PENGUIN-49 integrity interview — NOT a lie detector or authorization mechanism.')
    answers = []
    for i, question in enumerate(QUESTIONS, 1):
        print(f'\n{i:02d}/49 {question}')
        answer = input('Answer (or type skip): ').strip()
        status = 'SKIPPED' if answer.lower() == 'skip' else 'ANSWERED'
        answers.append({'question_number': i, 'question': question, 'status': status,
                        'answer': None if status == 'SKIPPED' else answer})
    payload = {'event_type': 'PENGUIN49_INTERVIEW', 'corpus_id': 'PENGUIN-49',
               'corpus_version': '1.0.0', 'corpus_blake3': corpus_digest(),
               'responses': answers, 'response_count': len(answers),
               'authorization': {'decision': 'NOT_EVALUATED', 'authority_ref': None},
               'result': 'RECORDED_NOT_ASSESSED'}
    event = append_event(ledger, payload)
    print(f"\nRecorded sequence {event['sequence']} — BLAKE3 {event['event_hash']}")
