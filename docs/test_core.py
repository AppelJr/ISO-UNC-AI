import tempfile, unittest
from pathlib import Path
from penguin49.blake3 import hexdigest
from penguin49.corpus import QUESTIONS
from penguin49.ledger import append_event, verify

class CoreTests(unittest.TestCase):
    def test_blake3_vectors(self):
        self.assertEqual(hexdigest(b''), 'af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262')
        self.assertEqual(hexdigest(b'abc'), '6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85')
    def test_corpus_is_49(self): self.assertEqual(len(QUESTIONS), 49)
    def test_append_and_verify_and_tamper(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / 'ledger.jsonl'
            append_event(p, {'event_type':'TEST','result':'NOT_RUN'})
            self.assertTrue(verify(p)[0])
            p.write_bytes(p.read_bytes().replace(b'NOT_RUN', b'FAIL'))
            self.assertFalse(verify(p)[0])

if __name__ == '__main__': unittest.main()
