<?php

declare(strict_types=1);

namespace App\Support;

use App\Domain\EventKind;
use App\Domain\GapCause;

/**
 * Plain words for every code the screens show (005 research R9, FR-011). Port of
 * crates/wattlark-server/src/ui/labels.rs; the enum matches are exhaustive, so a new event kind
 * or gap cause fails with an UnhandledMatchError until it has a label.
 */
final class Labels
{
    /** The device and machine states of the status API. */
    public const array STATES = ['recording', 'gap', 'relay_off', 'disabled', 'unassigned'];

    /** Rust `labels::account_status`. */
    public const array ACCOUNT_STATUS = ['ok' => 'OK', 'needs_password' => 'Password needs re-entry'];

    /** Rust `labels::machine_kind`. */
    public const array MACHINE_KINDS = ['washer' => 'Washer', 'dryer' => 'Dryer'];

    /** Every error code the API returns (contracts/http-api.md). */
    public const array ERROR_CODES = [
        'already_set_up',
        'audit_broken',
        'bad_credentials',
        'device_assigned_elsewhere',
        'internal',
        'invalid',
        'login_taken',
        'mac_taken',
        'method_not_allowed',
        'name_taken',
        'not_found',
        'not_local',
        'password_refused',
        'rate_limited',
        'scan_failed',
        'scan_running',
        'unauthenticated',
        'unsupported_driver',
    ];

    public static function state(string $s): string
    {
        return match ($s) {
            'recording' => 'Recording',
            'gap' => 'Not recording',
            'relay_off' => 'Relay switched off',
            'disabled' => 'Disabled',
            'unassigned' => 'No plug',
            default => 'Unknown state',
        };
    }

    public static function kind(EventKind $k): string
    {
        return match ($k) {
            EventKind::Gap => 'Not recording',
            EventKind::RelayOff => 'Relay switched off',
            EventKind::PlugRestarted => 'Plug restarted',
            EventKind::AddressChanged => 'Plug address changed',
            EventKind::WrongDevice => 'A different plug answered',
            EventKind::DeviceDisabled => 'Plug disabled',
            EventKind::DeviceEnabled => 'Plug enabled',
            EventKind::ClockAdjusted => 'Server clock adjusted',
            EventKind::StorageLow => 'Storage low',
        };
    }

    public static function cause(GapCause $c): string
    {
        return match ($c) {
            GapCause::ServerStopped => 'Server was stopped',
            GapCause::ServerOffline => 'Server lost its network',
            GapCause::RouterUnreachable => 'Server cannot reach the router',
            GapCause::PlugUnreachable => 'Plug not answering on the network',
            GapCause::PlugError => 'Plug answered with an error',
            GapCause::AuthFailed => 'Plug refused the account password',
            GapCause::PlugRestarted => 'Plug restarted',
        };
    }

    /** An event kind code from the API; an unknown code still reads as words. */
    public static function kindCode(string $code): string
    {
        $k = EventKind::tryFrom($code);

        return $k === null ? "Other event ({$code})" : self::kind($k);
    }

    /** A gap cause code from the API. */
    public static function causeCode(string $code): string
    {
        $c = GapCause::tryFrom($code);

        return $c === null ? "Other cause ({$code})" : self::cause($c);
    }

    public static function accountStatus(string $s): string
    {
        return match ($s) {
            'ok' => 'OK',
            'needs_password' => 'Password needs re-entry',
            default => 'Unknown',
        };
    }

    public static function machineKind(string $k): string
    {
        return match ($k) {
            'washer' => 'Washer',
            'dryer' => 'Dryer',
            default => 'Machine',
        };
    }

    public static function vendor(string $v): string
    {
        return match ($v) {
            'tplink' => 'TP-Link (Tapo)',
            default => 'Other vendor',
        };
    }

    /** What a change-history entry is about (data-model.md audit_log `entity`). */
    public static function auditEntity(string $e): string
    {
        return match ($e) {
            'shop' => 'Shop',
            'machine' => 'Machine',
            'account' => 'Account',
            'device' => 'Plug',
            'assignment' => 'Plug on machine',
            'user' => 'Owner',
            default => 'Item',
        };
    }

    /** What happened to it (data-model.md audit_log `action`). */
    public static function auditAction(string $a): string
    {
        return match ($a) {
            'create' => 'added',
            'enable' => 'enabled',
            'disable' => 'disabled',
            'set_password' => 'password re-entered',
            'assign' => 'put on',
            'unassign' => 'taken off',
            'status_change' => 'status changed',
            'address_change' => 'address changed',
            default => 'changed',
        };
    }

    /** The sentence shown for a refused action. */
    public static function error(string $code): string
    {
        return match ($code) {
            'already_set_up' => 'The owner is already set up. Sign in instead.',
            'audit_broken' => 'Changes are refused: the change history failed verification. See the system page.',
            'bad_credentials' => 'Sign-in failed. Check the login and password.',
            'device_assigned_elsewhere' => 'This plug is assigned to another machine.',
            'internal' => 'Something went wrong on the server.',
            'invalid' => 'Some values are not valid. See the marked fields.',
            'login_taken' => 'An account with this login already exists in this shop.',
            'mac_taken' => 'A plug with this MAC address is already registered.',
            'method_not_allowed' => 'That action is not allowed.',
            'name_taken' => 'That name is already used.',
            'not_found' => 'That item does not exist.',
            'not_local' => 'Setup must be done on the server machine.',
            'password_refused' => "The plugs refused this account's password.",
            'rate_limited' => 'Too many attempts — wait a minute and try again.',
            'scan_failed' => 'The scan failed.',
            'scan_running' => 'A scan is already running for this shop. Wait for it to finish.',
            'unauthenticated' => 'Sign in first.',
            'unsupported_driver' => 'That plug type is not supported.',
            default => 'The server refused the action.',
        };
    }

    /**
     * The `labels` shared prop (contracts/ui-pages.md): cause, kind and state words for the
     * client, so the live view uses the same labels.
     *
     * @return array{causes: array<string, string>, kinds: array<string, string>, states: array<string, string>}
     */
    public static function shared(): array
    {
        $causes = [];
        foreach (GapCause::cases() as $c) {
            $causes[$c->value] = self::cause($c);
        }
        $kinds = [];
        foreach (EventKind::cases() as $k) {
            $kinds[$k->value] = self::kind($k);
        }
        $states = [];
        foreach (self::STATES as $s) {
            $states[$s] = self::state($s);
        }

        return [
            'causes' => $causes, 'kinds' => $kinds, 'states' => $states,
            'account_status' => self::ACCOUNT_STATUS, 'machine_kinds' => self::MACHINE_KINDS,
        ];
    }
}
