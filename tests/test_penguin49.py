import tempfile
from pathlib import Path

from penguin49.blake3 import hexdigest
from penguin49.corpus import QUESTIONS
from penguin49.ledger import append_event, verify


def test_blake3_known_answer_vectors():
    assert hexdigest(b"") == "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
    assert hexdigest(b"abc") == "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"


def test_corpus_contains_49_questions():
    assert len(QUESTIONS) == 49


def test_append_verify_and_tamper_detection():
    with tempfile.TemporaryDirectory() as directory:
        ledger = Path(directory) / "ledger.jsonl"
        append_event(ledger, {"event_type": "TEST", "result": "NOT_RUN"})
        valid, _detail, count = verify(ledger)
        assert valid is True
        assert count == 1

        ledger.write_bytes(ledger.read_bytes().replace(b"NOT_RUN", b"FAIL"))
        valid, _detail, count = verify(ledger)
        assert valid is False
        assert count == 0
