import argparse
from pathlib import Path
from .ledger import collect, verify, corpus_digest

def main():
    p = argparse.ArgumentParser(prog='penguin49', description='PENGUIN-49 integrity evidence collector')
    s = p.add_subparsers(dest='command', required=True)
    c = s.add_parser('collect'); c.add_argument('--ledger', default='data/penguin49.jsonl')
    v = s.add_parser('verify'); v.add_argument('--ledger', default='data/penguin49.jsonl')
    s.add_parser('corpus-digest')
    a = p.parse_args()
    if a.command == 'collect': collect(Path(a.ledger))
    elif a.command == 'verify':
        ok, detail, count = verify(Path(a.ledger))
        print(('PASS' if ok else 'FAIL') + f': {detail}; records={count}')
        raise SystemExit(0 if ok else 1)
    else: print(corpus_digest())

if __name__ == '__main__': main()
