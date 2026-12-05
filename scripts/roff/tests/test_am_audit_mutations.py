"""AM comparator mutations based on the fixed CVS terminal reference."""
import unittest

from scripts.roff.audit.audit_roff_fidelity import compare_rendered
from scripts.roff.lib.fidelity.text import missing_visible_source_urls, strip_reference_chrome


class FooterNormalizationMutations(unittest.TestCase):
    def test_quoted_os_and_normalized_date_preserve_authored_words(self):
        # mandoc_normdate (mandoc.c), post_os (mdoc_validate.c), and the
        # print_*_foot functions resolve these fields before emitting them.
        # The fixed UTF-8 oracle produced this body and footer at width 78 for
        # both complete sources below (terminal overstrikes removed here).
        body = "Mac OS X March 15, 2007"
        reference = (
            "PROBE(1)                    General Commands Manual                   PROBE(1)\n\n"
            "DESCRIPTION\n     " + body + "\n\n"
            "Mac OS X                        March 15, 2007                        PROBE(1)\n"
        )
        for source in (
            '.Dd Mar 15, 2007\n.Dt PROBE 1\n.Os "Mac OS X"\n'
            '.Sh DESCRIPTION\n' + body + '\n',
            '.TH PROBE 1 "Mar 15, 2007" "Mac OS X"\n'
            '.SH DESCRIPTION\n' + body + '\n',
        ):
            with self.subTest(source=source):
                cleaned = strip_reference_chrome(reference, source)
                self.assertEqual(cleaned.count(body), 1)
                self.assertNotIn('PROBE(1)', cleaned)
                original = compare_rendered('probe', source.encode(), reference, 'DESCRIPTION\n' + body, 'mandoc').finding
                mutated = compare_rendered('probe', source.encode(), reference,
                                           'DESCRIPTION\nUnrelated author text', 'mandoc').finding
                self.assertEqual(original.missing_tokens, [])
                self.assertIn('March', mutated.missing_tokens)
                # A different final date cannot be authenticated as this footer.
                mismatched = reference.replace('2007                        PROBE',
                                               '2008                        PROBE')
                self.assertIn('2008', strip_reference_chrome(mismatched, source))

    def test_wrapped_footer_does_not_consume_identical_body(self):
        # The fixed UTF-8 oracle at width 40 splits the OS into its own row.
        source = ('.Dd Mar 15, 2007\n.Dt PROBE 1\n'
                  '.Os "Uniquehost Example Distribution"\n.Sh DESCRIPTION\n'
                  'Uniquehost Example Distribution\n')
        reference = (
            'PROBE(1)         General Commands Manual\n\nDESCRIPTION\n'
            '     Uniquehost Example Distribution\n\n'
            'Uniquehost Example Distribution\n'
            '             March 15, 2007     PROBE(1)\n'
        )
        cleaned = strip_reference_chrome(reference, source)
        self.assertEqual(cleaned.count('Uniquehost Example Distribution'), 1)
        self.assertNotIn('March', cleaned)
        self.assertNotIn('PROBE(1)', cleaned)
        altered = reference.replace('Distribution\n             March',
                                    'Different\n             March')
        self.assertIn('Different', strip_reference_chrome(altered, source))


class BoundedUriMutations(unittest.TestCase):
    def test_explicit_targets_require_complete_bounded_occurrences(self):
        # man_term.c post_UR writes the target inside angle brackets. The fixed
        # UTF-8 oracle emitted both rows from this exact source at width 78.
        url = 'https://host.example/route-one'
        source = ('.TH PROBE 1 "March 15, 2007" "Local"\n.SH DESCRIPTION\n'
                  f'.UR {url}\nEvidence\n.UE\n.PP\n'
                  f'.UR {url}\nEvidence\n.UE\n')
        reference = f'Evidence <{url}>\n\nEvidence <{url}>\n'
        self.assertEqual(missing_visible_source_urls(source, reference, reference), [])
        for suffix in (';extra', ':extra', '!extra', "'extra", '(extra)'):
            with self.subTest(suffix=suffix):
                mutated = reference.replace(f'<{url}>', f'<{url}{suffix}>', 1)
                self.assertEqual(missing_visible_source_urls(source, reference, mutated), [url])
        self.assertEqual(missing_visible_source_urls(
            source, reference, reference.replace(f'<{url}>', '', 1)), [url])
        self.assertEqual(missing_visible_source_urls(
            source, reference, reference.replace(f'<{url}>', f'⟨{url}⟩')), [])
        self.assertEqual(missing_visible_source_urls(
            source, reference, reference.replace(f'<{url}>', url)), [])
        self.assertEqual(missing_visible_source_urls(
            source, reference, reference.replace('route-one', 'route-\n    one')), [])


if __name__ == '__main__':
    unittest.main()
