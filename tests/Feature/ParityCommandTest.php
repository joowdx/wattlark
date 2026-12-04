<?php

// T104: `wattlark:parity` (contracts/cli.md, research.md R15, data-model.md Parity report, 006 US4-AS1).
// Every case reads the fixture specs and a fixture JUnit log under tests/Fixtures/parity with
// `--no-run`, so Pest never runs itself. The report goes to a temp file.

const PAR_FIXTURES = 'tests/Fixtures/parity';

/** The fixture specs hold 9 IDs: 001 US1-AS1, US1-AS2, SC-001, SC-002; 005 AS1-1, SC-001; 006 US1-AS1, SC-001, SC-001a. */
function parOptions(string $junit, string $output): array
{
    return [
        '--no-run' => true,
        '--specs' => base_path(PAR_FIXTURES.'/specs'),
        '--junit' => base_path(PAR_FIXTURES.'/'.$junit),
        '--output' => $output,
    ];
}

/** The report's table row for `$id`, split into its cells. */
function parRow(string $report, string $id): array
{
    preg_match('/^\| '.preg_quote($id, '/').' \|.*$/m', $report, $m);
    expect($m)->not->toBeEmpty("no row for $id");

    return array_map('trim', explode(' | ', substr($m[0], 2, -2)));
}

beforeEach(function (): void {
    $this->parOut = sys_get_temp_dir().'/wattlark-parity-'.bin2hex(random_bytes(6)).'/parity.md';
});

afterEach(function (): void {
    @unlink($this->parOut);
    @rmdir(dirname($this->parOut));
});

test('f006_us4_as1_all_covered_exits_0', function (): void {
    $this->artisan('wattlark:parity', parOptions('all-pass.junit.xml', $this->parOut))->assertExitCode(0);

    $report = (string) file_get_contents($this->parOut);
    expect($report)->toContain('| ID | tests | result | missing |')
        ->and(preg_match_all('/^\| \d{3}\//m', $report))->toBe(9);
    expect(parRow($report, '001/US1-AS1'))->toBe(['001/US1-AS1', '`us1_as1_registers`, `us1_as1_dataset with data set "(1)"`, `us1_as1_dataset with data set "(2)"`', 'pass', '']);
    expect(parRow($report, '005/AS1-1')[2])->toBe('pass');
    expect(parRow($report, '001/SC-001')[1])->toBe('`sc001_windows_filled`');
    expect(parRow($report, '005/SC-001')[1])->toBe('`f005_sc001_walkthrough`');
    expect(parRow($report, '006/US1-AS1')[1])->toBe('`f006_us1_as1_parity`');
    expect(parRow($report, '006/SC-001')[1])->toBe('`f006_sc001_all_pass`');
    expect(parRow($report, '006/SC-001a')[1])->toBe('`f006_sc001a_walk`');
    expect($report)->not->toContain('unrelated_helper_test')
        ->and($report)->toContain("\n## Decisions\n");
});

test('f006_us4_as1_missing_id_exits_1_and_is_listed', function (): void {
    $this->artisan('wattlark:parity', parOptions('missing.junit.xml', $this->parOut))
        ->expectsOutputToContain('missing: 001/SC-002')
        ->doesntExpectOutputToContain('failing:')
        ->assertExitCode(1);

    expect(parRow((string) file_get_contents($this->parOut), '001/SC-002'))->toBe(['001/SC-002', '', 'none', 'yes']);
});

test('f006_us4_as1_failing_test_exits_1_and_is_listed', function (): void {
    $this->artisan('wattlark:parity', parOptions('failing.junit.xml', $this->parOut))
        ->expectsOutputToContain('failing: 001/US1-AS2')
        ->doesntExpectOutputToContain('missing:')
        ->assertExitCode(1);

    expect(parRow((string) file_get_contents($this->parOut), '001/US1-AS2'))->toBe(['001/US1-AS2', '`us1_as2_records`', 'fail', '']);
});

test('f006_us4_as1_decisions_section_survives_regeneration', function (): void {
    $decisions = "## Decisions\n\nOwner rulings, kept by hand.  \n\n- 001/SC-002: the owner accepts the old behaviour.\n- a note with a | pipe and `code`\n\n\ttrailing tab line\n";
    @mkdir(dirname($this->parOut), 0o700, true);
    file_put_contents($this->parOut, "# Parity report\n\n| ID | tests | result | missing |\n|---|---|---|---|\n| 001/OLD | | stale | yes |\n\n".$decisions);

    $this->artisan('wattlark:parity', parOptions('all-pass.junit.xml', $this->parOut))->assertExitCode(0);
    $first = (string) file_get_contents($this->parOut);
    expect($first)->toEndWith("\n\n".$decisions)
        ->and($first)->not->toContain('001/OLD')
        ->and(substr_count($first, '## Decisions'))->toBe(1);

    $this->artisan('wattlark:parity', parOptions('all-pass.junit.xml', $this->parOut))->assertExitCode(0);
    expect((string) file_get_contents($this->parOut))->toBe($first);
});

test('f006_us4_as1_decision_line_covers_an_id', function (): void {
    @mkdir(dirname($this->parOut), 0o700, true);
    file_put_contents($this->parOut, "## Decisions\n\n- 001/SC-002: the owner ruled this out of scope.\n");

    $this->artisan('wattlark:parity', parOptions('missing.junit.xml', $this->parOut))
        ->doesntExpectOutputToContain('missing:')
        ->assertExitCode(0);

    expect(parRow((string) file_get_contents($this->parOut), '001/SC-002'))->toBe(['001/SC-002', '', 'decision', '']);
});

test('f006_us4_as1_no_run_without_a_log_refuses', function (): void {
    $options = parOptions('all-pass.junit.xml', $this->parOut);
    $options['--junit'] = dirname($this->parOut).'/none.xml';

    $this->artisan('wattlark:parity', $options)
        ->expectsOutputToContain('no JUnit log')
        ->assertExitCode(1);

    expect(file_exists($this->parOut))->toBeFalse();
});
