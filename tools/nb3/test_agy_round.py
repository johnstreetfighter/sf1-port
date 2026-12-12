"""Tests for agy_round.py's checks, against a fake agy brain folder laid out
as agy 1.4.2 writes it (one folder per subagent conversation, a transcript
whose tool-call arguments are JSON-encoded strings, images at the top).

run: python -m unittest tools/nb3/test_agy_round.py   (from the repo root)
"""
import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agy_round as ar  # noqa: E402

PROMPT = "Sprite sheet continuation for the fighter in Image 1. Copy Image 1's left figure exactly."


def transcript_line(name, prompt, refs, aspect='16:9'):
    args = {'AspectRatio': json.dumps(aspect), 'ImageName': json.dumps(name),
            'ImagePaths': json.dumps(refs), 'Prompt': json.dumps(prompt)}
    return json.dumps({'step_index': 1, 'source': 'MODEL', 'tool_calls': [{'name': 'generate_image', 'args': args}]})


class Brain:
    def __init__(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        self.n = 0

    def conversation(self, lines, images=()):
        self.n += 1
        conv = os.path.join(self.root, f'conv{self.n}')
        logs = os.path.join(conv, '.system_generated', 'logs')
        os.makedirs(logs)
        with open(os.path.join(logs, 'transcript.jsonl'), 'w', encoding='utf-8') as fh:
            fh.write('\n'.join(lines) + '\n')
        for img in images:
            open(os.path.join(conv, img), 'wb').close()


class AgyRoundTest(unittest.TestCase):
    def setUp(self):
        self.brain = Brain()
        self.addCleanup(self.brain.tmp.cleanup)
        self.refs = [os.path.abspath('a.jpg'), os.path.abspath('b.jpg')]

    def test_verbatim_round_passes(self):
        for i in (1, 2):
            self.brain.conversation([transcript_line(f'kicks_ab12cd_c{i}', PROMPT, self.refs)], [f'kicks_ab12cd_c{i}_179711250{i}.jpg'])
        calls = ar.calls_for('kicks_ab12cd', brain=self.brain.root)
        self.assertEqual([c[0] for c in calls], ['kicks_ab12cd_c1', 'kicks_ab12cd_c2'])
        self.assertEqual(ar.check_calls(calls, PROMPT, self.refs, 2), [])
        self.assertEqual(len(ar.images_for('kicks_ab12cd', brain=self.brain.root)), 2)

    def test_rewritten_prompt_fails(self):
        self.brain.conversation([transcript_line('kicks_ab12cd_c1', PROMPT + ' Highly detailed.', self.refs)])
        bad = ar.check_calls(ar.calls_for('kicks_ab12cd', brain=self.brain.root), PROMPT, self.refs, 1)
        self.assertTrue(any('prompt was changed' in b for b in bad), bad)

    def test_retry_or_missing_reference_fails(self):
        self.brain.conversation([transcript_line('kicks_ab12cd_c1', PROMPT, self.refs),
                                 transcript_line('kicks_ab12cd_c1', PROMPT, self.refs[:1])])
        bad = ar.check_calls(ar.calls_for('kicks_ab12cd', brain=self.brain.root), PROMPT, self.refs, 1)
        self.assertTrue(any('2 generate_image calls, expected 1' in b for b in bad), bad)
        self.assertTrue(any('references' in b for b in bad), bad)

    def test_other_rounds_are_ignored(self):
        self.brain.conversation([transcript_line('crouch_999999_c1', 'other', self.refs)], ['crouch_999999_c1_1.jpg'])
        self.assertEqual(ar.calls_for('kicks_ab12cd', brain=self.brain.root), [])
        self.assertEqual(ar.images_for('kicks_ab12cd', brain=self.brain.root), [])

    def test_request_carries_prompt_and_refs(self):
        req = ar.build_request(PROMPT, self.refs, '16:9', 2, 'kicks_ab12cd')
        self.assertIn('PROMPT\n' + PROMPT + '\nPROMPT', req)
        self.assertIn('Image 2: ' + self.refs[1], req)
        self.assertIn('kicks_ab12cd_c<i>', req)

    def test_ledger_entry_shape(self):
        ref = os.path.join(self.brain.root, 'sheet.jpg')
        with open(ref, 'wb') as fh:
            fh.write(b'x')
        e = ar.ledger_entry('2026-12-12T22:00:00Z', 'standing kicks', 'conv', 2, (1344, 756), ['#000000'], [ref], ['his stance'], PROMPT)
        self.assertEqual(e['unit'], 'antigravity-images')
        self.assertEqual(e['cost'], 2)
        self.assertEqual(e['references'][0]['upload'], '2d711642b726: his stance')

    def test_conversation_id_from_stream(self):
        stream = 'jetski: note\n' + json.dumps({'event': 'init', 'conversation_id': 'abc', 'init': {}}) + '\n'
        self.assertEqual(ar.conversation_id(stream), 'abc')


if __name__ == '__main__':
    unittest.main()
