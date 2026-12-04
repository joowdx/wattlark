# PHP feature tests → Rust tests (T028)

Every `test(…)` under the PHP `tests/Feature/**` maps to one of:

- **mapped**: an existing Rust test covers it.
- **ported**: a Rust test added by T028 covers it.
- **difference**: intentional, with the research.md decision.
- **later**: owned by a later task.

Totals: 229 PHP tests; 146 mapped, 47 ported, 31 difference, 5 later.

Rust paths are under `tests/`. `f005_sse/` stands for `f005_shops_status_events/`, `f005_ma/` for `f005_machines_accounts/`.

## AppendOnlyTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| readings_cannot_be_updated | mapped | f001_append_only.rs::f001_readings_cannot_be_updated |
| young_readings_cannot_be_deleted_even_with_a_summary | mapped | f001_append_only.rs::f001_young_readings_cannot_be_deleted_even_with_a_summary |
| old_readings_need_a_minute_summary_before_deletion | mapped | f001_append_only.rs::f001_old_readings_need_a_minute_summary_before_deletion |
| events_cannot_be_deleted_and_only_open_ones_can_be_closed | mapped | f001_append_only.rs::f001_events_cannot_be_deleted_and_only_open_ones_can_be_closed |
| audit_log_cannot_be_changed_or_forked | mapped | f001_append_only.rs::f001_audit_log_cannot_be_changed_or_forked |
| server_runs_only_heartbeat_changes | mapped | f001_append_only.rs::f001_server_runs_only_heartbeat_changes |
| assignment_history_can_only_be_closed | mapped | f001_append_only.rs::f001_assignment_history_can_only_be_closed |

## AuditVerifyTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| sc008_edited_data_is_caught | mapped | f001_audit_verify.rs::f001_sc008_edited_data_is_caught |
| sc008_edited_actor_or_time_is_caught | mapped | f001_audit_verify.rs::f001_sc008_edited_actor_is_caught, f001_sc008_edited_time_is_caught |
| sc008_deleted_entry_is_caught | mapped | f001_audit_verify.rs::f001_sc008_deleted_entry_is_caught |
| sc008_swapped_entries_are_caught | mapped | f001_audit_verify.rs::f001_sc008_swapped_entries_are_caught |
| sc008_forged_hash_is_caught | mapped | f001_audit_verify.rs::f001_sc008_forged_hash_is_caught |
| broken_chain_refuses_writes_now_and_after_restart | ported | f001_audit_gate.rs::broken_chain_refuses_writes_now_and_after_restart |

## AuthTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| setup_only_from_loopback | mapped | f001_api_auth.rs::setup_only_from_loopback |
| setup_only_once_and_audited_once | mapped | f001_api_auth.rs::setup_only_once_and_audited_once |
| setup_validates_login_and_password | mapped | f001_api_auth.rs::setup_validates_login_and_password |
| setup_response_sets_an_http_only_cookie | mapped | f001_api_auth.rs::setup_response_sets_an_http_only_cookie |
| login_with_bad_password_is_401 | mapped | f001_api_auth.rs::login_with_bad_password_is_401 |
| login_is_rate_limited_per_minute | mapped | f001_api_auth.rs::login_is_rate_limited_per_minute |
| me_requires_a_session_and_returns_the_user | mapped | f001_api_auth.rs::me_requires_a_session_and_returns_the_user |
| session_expires | mapped | f001_api_auth.rs::session_expires |
| logout_ends_the_session | mapped | f001_api_auth.rs::logout_ends_the_session |
| unknown_routes_are_json_404 | mapped | f001_api_auth.rs::unknown_routes_are_json_404 |

## BenchCompareTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| f006_us1_as2_new_hour_covers_as_many_seconds_and_misses_only_inside_gaps | later | T040 bench gate |
| f006_us1_as2_fewer_covered_seconds_than_rust_fails | later | T040 bench gate |
| f006_us1_as2_a_missing_second_outside_a_gap_fails | later | T040 bench gate |
| bench_compare_refuses_bad_input | later | T040 bench gate |
| bench_compare_needs_a_run_of_the_new_server | later | T040 bench gate |

## ContractSystemTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| health_needs_no_auth_and_has_only_its_fields | mapped | f001_api_system.rs::health_needs_no_auth_and_has_only_its_fields |
| health_reports_low_storage_and_one_event_per_shop | mapped | f001_api_system.rs::health_reports_low_storage_and_one_event_per_shop; f001_retention.rs::f001_fr031_low_storage_opens_one_event_per_shop |
| storage_is_checked_at_startup_and_hourly | difference | R3: a recorder tick, not a startup hook (T018 note); the check is f001_retention.rs::f001_fr031_* |
| health_when_free_space_cannot_be_read | mapped | f001_api_system.rs::health_when_free_space_cannot_be_read |
| audit_lists_newest_first_with_limit_and_before_seq | mapped | f001_api_system.rs::audit_lists_newest_first_with_limit_and_before_seq |
| audit_verify_on_an_intact_chain | mapped | f001_api_system.rs::audit_verify_on_an_intact_chain |
| audit_endpoints_need_the_owner | mapped | f001_api_system.rs::audit_endpoints_need_the_owner |

## ContractUs1Test.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| shops_routes | mapped | f001_api_us1.rs::shops_routes |
| machines_routes | mapped | f001_api_us1.rs::machines_routes |
| machine_device_assignment | mapped | f001_api_us1.rs::machine_device_assignment |
| accounts_routes | mapped | f001_api_us1.rs::accounts_routes |
| scan_and_devices_routes | mapped | f001_api_us1_scan.rs::scan_and_devices_routes |
| scan_can_target_one_plug_ip | mapped | f001_api_us1_scan.rs::scan_can_target_one_plug_ip |
| one_scan_at_a_time_per_shop | mapped | f001_api_us1_scan.rs::one_scan_at_a_time_per_shop |
| unscanned_plug_registers_with_null_model_and_open_gap | mapped | f001_api_us1_scan.rs::unscanned_plug_registers_with_null_model_and_open_gap |
| scan_refused_password_is_422 | mapped | f001_api_us1_scan.rs::scan_refused_password_is_422 |

## ContractUs3Test.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| status_route | mapped | f001_api_us3.rs::status_route |
| live_route_sends_state_then_readings | mapped | f001_api_us3.rs::live_route_sends_state_then_readings |
| events_route_filters_and_pages | mapped | f001_api_us3_history.rs::events_route_filters_and_pages |
| readings_route | mapped | f001_api_us3_history.rs::readings_route |
| enable_disable_routes | mapped | f001_api_us3.rs::enable_disable_routes |
| status_route_reads_the_live_snapshot | difference | R4: one process, in-memory LiveFeed; no snapshot file |
| live_route_reads_the_live_snapshot | difference | R4: one process, in-memory LiveFeed; no snapshot file |

## ImportTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| f006_us3_as1_every_table_keeps_its_counts_and_checksums_and_the_report_lists_them | ported | us3_import.rs::f006_us3_as1_every_table_keeps_its_counts_and_checksums_and_the_report_lists_them |
| f006_us3_as1_without_target_imports_into_wattlark_db | ported | us3_import.rs::f006_us3_as1_every_table_keeps_its_counts_and_checksums_and_the_report_lists_them (the target is always the app database) |
| f006_us3_as2_chain_verifies_and_the_first_new_change_extends_it | ported | us3_import.rs::f006_us3_as2_the_chain_verifies_and_the_first_new_change_extends_it |
| f006_us3_as3_the_sealed_password_decrypts_and_the_plug_records | ported | us3_import.rs::f006_us3_as3_the_sealed_password_opens_and_the_plug_records |
| f006_us3_as4_the_old_owner_password_signs_in | ported | us3_import.rs::f006_us3_as4_the_old_owner_password_signs_in |
| f006_us3_as5_a_tampered_audit_log_exits_3_and_writes_nothing | ported | us3_import.rs::f006_us3_as5_a_tampered_change_history_exits_3_and_writes_nothing |
| import_exits_2_while_the_old_server_holds_its_lock | ported | us3_import/refusals.rs::import_exits_2_while_the_old_server_holds_its_lock |
| import_exits_4_when_the_target_exists | ported | us3_import/refusals.rs::import_exits_4_when_the_database_already_holds_records |
| import_exits_5_without_twice_the_source_size_free | ported | us3_import/refusals.rs::import_exits_5_without_twice_the_source_size_free |
| import_exits_6_when_the_master_key_does_not_match | ported | us3_import/refusals.rs::import_exits_6_when_the_master_key_does_not_match |
| import_exits_6_when_the_master_key_is_missing | ported | us3_import/refusals.rs::import_exits_6_when_the_master_key_is_missing |
| import_exits_7_and_removes_the_temp_copy_when_a_table_differs_after_copy | ported | us3_import/refusals.rs::import_exits_7_and_rolls_back_when_a_table_differs_after_copy |
| import_exits_7_when_the_chain_breaks_after_copy | ported | us3_import/refusals.rs::import_exits_7_when_the_chain_breaks_after_copy |
| f006_sc002_every_table_same_count_no_differing_value_and_chain_verifies | ported | us3_import.rs::f006_sc002_every_value_comes_across_unchanged |

## LiveStreamTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| opening_snapshot_is_sorted_by_device_id_state_then_reading | mapped | f001_live.rs::the_stream_opens_with_each_plug_of_the_shop_by_id_state_then_reading |
| events_have_alphabetical_keys_and_no_id_or_retry_fields | mapped | f001_live.rs::the_stream_opens_with_each_plug_of_the_shop_by_id_state_then_reading (keys); id/retry are the framework EventStream's (R4) |
| a_reading_about_once_a_second_and_a_state_only_on_change | ported | f001_api_us3.rs::a_reading_about_once_a_second_and_a_state_only_on_change |
| disabling_a_device_sends_disabled | ported | f001_api_us3.rs::disabling_a_device_sends_disabled |
| keep_alive_comment_every_15_s_and_the_stream_ends_after_10_minutes | difference | R4: framework EventStream keep-alive; the stream has no 10-minute cut-off |

## Load20PlugsTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| sc002_twenty_plugs_five_unreachable | mapped | f001_load_20_plugs.rs::sc002_twenty_plugs_five_unreachable |

## ParityCommandTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| f006_us4_as1_all_covered_exits_0 | ported | parity.rs::f006_us4_as1_all_covered_exits_0 |
| f006_us4_as1_missing_id_exits_1_and_is_listed | ported | parity.rs::f006_us4_as1_missing_id_exits_1_and_is_listed |
| f006_us4_as1_failing_test_exits_1_and_is_listed | difference | cli.md: the check reads test names, not a run; a failing test fails the same `cargo test` that runs parity.rs |
| f006_us4_as1_decisions_section_survives_regeneration | difference | cli.md: no report file is written; the Decisions section stays by hand in specs/006-laravel-rewrite/parity.md |
| f006_us4_as1_decision_line_covers_an_id | ported | parity.rs::f006_us4_as1_missing_unknown_and_gated_ids_are_told_apart (`OWNER_GATES` in src/support/parity.rs replaces decision lines) |
| f006_us4_as1_no_run_without_a_log_refuses | difference | cli.md: no JUnit log to need; the refusal kept is a missing spec folder, parity.rs::f006_us4_as1_without_a_spec_folder_refuses |

## ParityCoverageTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| f006_us1_as1_every_001_acceptance_id_has_a_test | ported | parity.rs::f006_us1_as1_every_001_acceptance_id_has_a_test |
| f006_us2_as1_every_005_acceptance_id_has_a_test | ported | parity.rs::f006_us2_as1_every_005_acceptance_id_has_a_test |

## RetentionTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| old_readings_are_summarised_then_deleted | mapped | f001_retention.rs::f001_t062_old_readings_are_summarised_then_deleted |
| retention_runs_at_startup_and_daily | difference | R3: a recorder tick, not a startup hook; the tick is f001_retention.rs::f001_t062_retention_tick_prunes |

## SchemaTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| builds the same schema as the Rust server | ported | us3_import.rs::the_migrations_build_the_old_servers_schema_but_for_users_and_sessions |

## Sc003CausesTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| sc003_each_provoked_cause_is_recorded_as_that_cause | ported | f001_sc003_causes.rs::sc003_* (one test per dataset cause, 14) |

## SecretsTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| key_file_is_created_owner_only | mapped | f001_secrets.rs::f001_key_file_is_created_owner_only |
| refuses_a_key_readable_by_others | mapped | f001_secrets.rs::f001_refuses_a_key_readable_by_others |
| server_refuses_to_start_with_a_loose_key | ported | f001_secrets.rs::f001_server_refuses_to_start_with_a_loose_key |
| round_trip_and_tamper_checks | mapped | f001_secrets.rs::f001_round_trip_and_tamper_checks |
| refuses a key file of the wrong length | mapped | f001_secrets.rs::f001_refuses_a_key_of_the_wrong_length |
| the bench key loads | ported | f001_secrets.rs::f001_the_bench_key_loads |
| sealed vector decrypts with the known key and account id AAD | ported | f001_secrets.rs::f001_sealed_vectors_decrypt_with_the_known_key_and_account_id_aad |
| argon2id vector verifies with the right password only | ported | us3_import.rs::argon2id_vectors_verify_with_the_right_password_only |
| a PHP-made owner hash uses the Rust parameters and verifies | difference | R6: bcrypt through the framework hasher; no PHP-made hashes |
| an unknown username still costs one hash | difference | R6: the framework session guard does the sign-in |
| a Secret never shows its value | mapped | models.rs::sealed_password_never_serialized; compile_fail doctest in src/services/secret_box.rs |

## ServeBindTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| loopback_bind_keeps_serving_after_setup | difference | R6: framework `serve` binds; setup is loopback-checked per request (T018 note) |
| wildcard_bind_keeps_serving_after_setup | difference | R6: framework `serve` binds (T018 note) |
| wildcard_bind_keeps_serving_when_owner_exists | difference | R6: framework `serve` binds (T018 note) |
| serve_listens_on_loopback_until_an_owner_exists_then_on_the_wildcard_bind | difference | R6: one listener; setup refused off-loopback instead (f001_api_auth.rs::setup_only_from_loopback) |
| serve_restarts_the_web_child_after_it_exits | difference | R6: one process, no web child (T018 note) |
| serve_stops_cleanly_on_sigterm | difference | R6: framework `serve` shutdown (T018 note) |
| serve_refuses_a_bind_that_is_not_host_port | difference | R6: framework `serve` parses the bind (T018 note) |
| listeners_follow_the_owner_and_the_bind | difference | R6: one listener (T018 note) |
| bind_addresses_must_be_ip_and_port | difference | R6: framework `serve` parses the bind (T018 note) |

## SingleInstanceTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| second_lock_on_the_same_dir_fails | mapped | f001_single_instance.rs::f001_second_lock_on_the_same_file_fails |
| lock_is_released_when_dropped | mapped | f001_single_instance.rs::f001_lock_is_released_when_dropped |
| second_server_process_exits_with_an_error | mapped | f001_single_instance.rs::f001_second_server_process_exits_with_an_error |
| f006_us1_as3_a_lock_held_by_another_process_stops_serve_with_exit_1 | ported | f001_single_instance.rs::f006_us1_as3_a_lock_held_by_another_process_stops_serve_with_exit_1 |

## Us1RegisterAndRecordTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| us1_as1_register_starts_recording_within_10s | mapped | f001_register_and_record.rs::us1_as1_register_starts_recording_within_10s |
| us1_as2_95_percent_of_2s_windows_filled | mapped | f001_register_and_record.rs::us1_as2_95_percent_of_2s_windows_filled |
| us1_as3_recording_resumes_after_restart | mapped | f001_register_and_record.rs::us1_as3_recording_resumes_after_restart |
| us1_as4_duplicate_mac_rejected | mapped | f001_register_and_record.rs::us1_as4_duplicate_mac_rejected |
| plug_replaced_readings_follow_assignment_history | mapped | f001_register_and_record.rs::plug_replaced_readings_follow_assignment_history |

## Us1SecretsNeverLeakTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| us1_as5_accounts_never_show_password | ported | f001_secrets_never_leak.rs::us1_as5_accounts_never_show_password |
| sc005_ui_forms_never_show_password | ported | f001_secrets_never_leak.rs::sc005_ui_forms_never_show_password |
| sc005_api_responses_logs_and_database_never_show_password | ported | f001_secrets_never_leak.rs::sc005_api_responses_logs_and_database_never_show_password |

## Us2ClockAndKeyTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| startup_after_a_5_minute_stop_creates_server_stopped_gaps_for_enabled_devices | mapped | f001_clock_and_key.rs::startup_after_a_5_minute_stop_creates_server_stopped_gaps_for_enabled_devices |
| quick_restart_records_no_server_stopped_gap | mapped | f001_clock_and_key.rs::quick_restart_records_no_server_stopped_gap |
| events_left_open_by_a_stopped_server_close_at_its_last_heartbeat | mapped | f001_clock_and_key.rs::events_left_open_by_a_stopped_server_close_at_its_last_heartbeat |
| host_sleep_records_server_stopped_gaps | mapped | f001_clock_and_key.rs::host_sleep_records_server_stopped_gaps |
| a_2_minute_wall_clock_jump_creates_clock_adjusted_once_per_shop | mapped | f001_clock_and_key.rs::a_2_minute_wall_clock_jump_creates_clock_adjusted_once_per_shop |
| small_wall_clock_corrections_are_ignored | mapped | f001_clock_and_key.rs::small_wall_clock_corrections_are_ignored |
| missing_master_key_marks_accounts_needs_password_and_keeps_ciphertext | mapped | f001_clock_and_key.rs::missing_master_key_marks_accounts_needs_password_and_keeps_ciphertext |

## Us2WitnessTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| us2_as1_unplug_records_plug_restarted_gap | mapped | f001_witness.rs::us2_as1_unplug_records_plug_restarted_gap |
| us2_as2_plug_off_wifi_records_plug_unreachable_until_readings_resume | mapped | f001_witness.rs::us2_as2_plug_off_wifi_records_plug_unreachable_until_readings_resume |
| us2_as3_server_network_loss_is_server_offline | mapped | f001_witness.rs::us2_as3_server_network_loss_is_server_offline |
| us2_as4_server_stopped_for_5_minutes_records_server_stopped_for_every_plug | mapped | f001_witness.rs::us2_as4_server_stopped_for_5_minutes_records_server_stopped_for_every_plug |
| us2_as5_changed_password_records_auth_failed_and_retries_once_a_minute | mapped | f001_witness_events.rs::us2_as5_changed_password_records_auth_failed_and_retries_once_a_minute |
| us2_as6_relay_switched_off_records_relay_off_until_back_on | mapped | f001_witness_events.rs::us2_as6_relay_switched_off_records_relay_off_until_back_on |
| us2_as7_restart_within_the_threshold_records_plug_restarted | mapped | f001_witness_events.rs::us2_as7_restart_within_the_threshold_records_plug_restarted |
| us2_as8_events_cannot_be_edited_or_deleted | mapped | f001_witness_events.rs::us2_as8_events_cannot_be_edited_or_deleted |

## Us3StatusTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| us3_as1_status_reading_at_most_2s_old | mapped | f001_status.rs::us3_as1_status_reading_at_most_2s_old |
| us3_as2_status_shows_gap_cause | mapped | f001_status.rs::us3_as2_status_shows_gap_cause |
| us3_as3_events_filtered_newest_first | mapped | f001_status_events.rs::us3_as3_events_filtered_newest_first |
| us3_as4_disable_recorded_with_owner | mapped | f001_status.rs::us3_as4_disable_recorded_with_owner |
| disable_closes_open_gap_and_relay_off | mapped | f001_status.rs::disable_closes_open_gap_and_relay_off |
| status_lists_plugs_on_no_machine_as_unassigned | mapped | f001_status.rs::status_lists_plugs_on_no_machine_as_unassigned |

## Us4RediscoveryTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| us4_as1_new_address_found_within_2_minutes | mapped | f001_rediscovery.rs::us4_as1_new_address_found_within_2_minutes |
| us4_as2_wrong_device_at_address_not_recorded | mapped | f001_rediscovery.rs::us4_as2_wrong_device_at_address_not_recorded |
| us4_two_plugs_swap_addresses | mapped | f001_rediscovery.rs::us4_two_plugs_swap_addresses |
| us4_rediscovery_scans_at_most_once_a_minute_per_shop | mapped | f001_rediscovery.rs::us4_rediscovery_scans_at_most_once_a_minute_per_shop |
| sc004_recording_resumes_within_2_minutes_after_each_address_change | ported | f001_rediscovery.rs::sc004_recording_resumes_within_2_minutes_after_each_address_change |

## Ui/As1PlugsTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| as1_6_scan_whole_network_lists_found_plugs | mapped | f005_plugs.rs::f005_as1_6_scan_whole_network_lists_found_plugs |
| as1_7_scan_one_ip_finds_plug_on_other_subnet | mapped | f005_plugs.rs::f005_as1_7_nothing_found_then_one_ip_finds_plug_on_other_subnet |
| as1_8_register_found_plug_then_status_shows_reading | mapped | f005_plugs.rs::f005_as1_8_register_found_plug_then_plugs_shows_it |
| as1_9_refused_password_shows_reenter_form | mapped | f005_plugs.rs::f005_as1_9_refused_password_shows_reenter_form |
| register_manually_by_mac_and_ip | mapped | f005_plugs.rs::f005_register_manually_by_mac_and_ip |
| invalid_scan_target_is_a_field_error | mapped | f005_plugs.rs::f005_invalid_scan_target_is_a_field_error |
| second_concurrent_scan_shows_already_running | mapped | f005_plugs.rs::f005_second_concurrent_scan_shows_already_running |
| scan_nothing_found_suggests_one_ip | mapped | f005_plugs.rs::f005_as1_7_nothing_found_then_one_ip_finds_plug_on_other_subnet |
| scan_results_without_a_scan_go_to_plugs | mapped | f005_plugs.rs::f005_as1_7_nothing_found_then_one_ip_finds_plug_on_other_subnet |
| disable_and_enable_a_plug_from_plugs | mapped | f005_plugs.rs::f005_disable_and_enable_a_plug_from_plugs |

## Ui/As1SetupTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| as1_1_setup_on_loopback_creates_owner_and_signs_in | mapped | f005_setup_and_session.rs::f005_as1_1_setup_makes_the_owner_signs_in_and_goes_home |
| as1_2_setup_from_lan_shows_explanation_no_form | mapped | f005_setup_and_session.rs::f005_as1_2_setup_from_the_lan_explains_and_refuses |
| as1_3_add_shop_with_zone_becomes_current | mapped | f005_sse/shops.rs::f005_as1_3_add_shop_with_zone_becomes_current |

## Ui/As2StatusTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| as2_1_status_lists_values_and_ages | mapped | f005_sse/status.rs::f005_as2_1_status_lists_values_and_ages |
| as2_2_gap_shows_cause_in_words_and_start | mapped | f005_sse/status.rs::f005_as2_2_gap_shows_cause_in_words_and_start |
| as2_4_unassigned_plugs_grouped | mapped | f005_sse/status.rs::f005_as2_4_unassigned_plugs_grouped |
| as2_5_needs_password_banner_links_to_reenter | mapped | f005_sse/status.rs::f005_as2_5_needs_password_banner_links_to_reenter |
| unreachable_plug_suggests_scanning_its_ip | mapped | f005_sse/status.rs::f005_as2_2_gap_shows_cause_in_words_and_start |
| status_of_an_unknown_shop_is_not_found | mapped | f005_sse/status.rs::f005_status_of_an_unknown_shop_is_not_found |

## Ui/As3ManageTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| as3_1_rename_deactivate_and_reactivate_machine | mapped | f005_machines_accounts.rs::f005_as3_1_rename_deactivate_and_reactivate_machine |
| as3_2_move_plug_with_confirm_two_audit_entries | mapped | f005_machines_accounts.rs::f005_as3_2_move_plug_with_confirm_two_audit_entries |
| as3_3_assign_held_plug_without_move_names_holder | mapped | f005_machines_accounts.rs::f005_as3_3_assign_held_plug_without_move_names_holder |
| as3_4_disable_plug_shows_disabled_not_fault | ported | f005_plug_disable.rs::f005_as3_4_disable_plug_shows_disabled_not_fault |
| as3_5_reenter_password_updates_status_and_time | mapped | f005_ma/account_screens.rs::f005_as3_5_reenter_password_sets_its_time |
| as3_6_settings_invalid_values_refused_beside_field | mapped | f005_sse/shops.rs::f005_as3_6_settings_invalid_values_refused_beside_field |
| changes_refused_when_history_broken_shows_reason | mapped | f005_ma/account_screens.rs::f005_changes_refused_when_history_broken_shows_reason; f005_sse/shops.rs::f005_as3_changes_refused_when_history_broken_shows_reason |
| as1_4_machines_add_one_and_refuse_a_taken_name | mapped | f005_machines_accounts.rs::f005_as1_4_machines_add_one_and_refuse_a_taken_name |
| as1_5_accounts_add_one_and_never_show_its_password | mapped | f005_ma/account_screens.rs::f005_as1_5_accounts_add_one_and_never_show_its_password |
| manage_pages_of_an_unknown_shop_or_machine_are_not_found | mapped | f005_ma/server_checks.rs::f005_manage_pages_of_an_unknown_shop_or_machine_are_not_found; f005_sse/shops.rs::f005_as3_settings_of_an_unknown_shop_are_not_found |

## Ui/As4EventsTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| as4_1_newest_first_with_duration_in_shop_zone | mapped | f005_sse/events.rs::f005_as4_1_newest_first_with_duration_in_shop_zone |
| as4_2_filters_round_trip_in_url | mapped | f005_sse/events.rs::f005_as4_2_filters_round_trip_in_url |
| as4_3_older_page_no_duplicates_or_skips | mapped | f005_sse/events.rs::f005_as4_3_older_page_no_duplicates_or_skips |
| from_after_to_refused | mapped | f005_sse/events.rs::f005_as4_from_after_to_refused |
| events_of_an_unknown_shop_are_not_found | mapped | f005_sse/events.rs::f005_as4_events_of_an_unknown_shop_are_not_found |
| local_midnight_is_the_first_instant_of_the_day_in_the_zone | mapped | f005_sse/events.rs::f005_as4_local_midnight_is_the_first_instant_of_the_day_in_the_zone |

## Ui/As5SystemTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| as5_1_low_storage_banner_on_every_page | mapped | f005_system.rs::f005_as5_1_low_storage_shows_on_the_system_page_and_as_a_banner |
| as5_2_verify_intact_and_broken | mapped | f005_system.rs::f005_as5_2_checking_the_history_intact_then_broken |
| as5_3_history_newest_first_paged_no_passwords | mapped | f005_system.rs::f005_as5_3_history_newest_first_paged_and_without_secrets |
| a_secret_field_is_never_shown | mapped | f005_system.rs::f005_as5_3_history_newest_first_paged_and_without_secrets |
| a_bad_before_seq_is_the_newest_page | mapped | f005_system.rs::f005_as5_3_a_bad_before_seq_is_the_newest_page |

## Ui/As6SessionTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| as6_1_protected_page_redirects_to_login_and_back | mapped | f005_setup_and_session.rs::f005_as6_1_a_guest_signs_in_and_returns_to_the_page_asked_for |
| as6_2_bad_credentials_one_generic_message_then_rate_limited | mapped | f005_setup_and_session.rs::f005_as6_2_bad_credentials_one_message_then_rate_limited |
| signing_in_goes_to_next_and_an_unsafe_next_goes_home | difference | R6: no `?next=`; the framework's intended URL (f005_as6_1) |
| as6_3_logout_ends_session_and_live_feed | mapped | f005_setup_and_session.rs::f005_as6_3_logging_out_ends_the_session |

## Ui/ErrorPagesTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| an_unknown_address_is_404_signed_in_or_not | mapped | f005_shared_props_and_errors.rs::f005_an_unknown_address_is_the_404_error_page_signed_in_or_not |
| a_refusal_on_a_get_is_the_error_page_with_its_status | difference | R6: the Error page renders only on the fallback route; GET refusals keep the framework response |
| a_403_is_the_error_page | difference | R6: Error page only on the fallback route; no 403 probe route |
| a_server_fault_is_500_without_its_details | difference | R6: Error page only on the fallback route; no 500 probe route |
| a_wrong_method_is_the_error_page | mapped | f005_shared_props_and_errors.rs::f005_a_wrong_method_is_refused (framework 405, not the Error page: R6) |
| the_json_api_keeps_its_error_bodies | mapped | f005_shared_props_and_errors.rs::f005_the_json_api_does_not_take_the_web_rules; f001_api_auth.rs::unknown_routes_are_json_404 |

## Ui/OldAddressesTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| f006_us2_as2_every_005_screen_opens_after_sign_in | mapped | f005_sse/shops.rs::f006_us2_as2_the_shop_screens_open_after_sign_in |
| f006_us2_as2_root_login_and_setup_still_answer | mapped | f005_setup_and_session.rs::f005_as1_1_setup_makes_the_owner_signs_in_and_goes_home, f005_as1_3_home_is_adding_a_shop_then_the_shop_status, f005_as6_1_a_guest_signs_in_and_returns_to_the_page_asked_for |
| f006_us2_as2_old_post_targets_still_work | difference | R6: resource routes only; no POST alias routes |
| f006_us2_as2_old_asset_addresses_are_gone | mapped | f005_sse/shops.rs::f006_us2_as2_old_asset_addresses_are_gone |

## Ui/SecurityHeadersTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| first_load_is_the_root_view_with_a_json_page_and_the_nonce_meta | ported | f005_web_rules.rs::f005_first_load_is_the_root_view_with_the_nonce_meta |
| every_response_gets_a_fresh_nonce | ported | f005_web_rules.rs::f005_every_response_gets_a_fresh_nonce |
| inertia_visits_carry_the_same_headers | ported | f005_web_rules.rs::f005_inertia_visits_carry_the_same_headers |
| redirects_and_error_pages_carry_them_too | ported | f005_web_rules.rs::f005_redirects_and_error_pages_carry_them_too |
| the_json_api_keeps_its_headers | difference | R6: the API takes the same security headers (T026); see f001_api_guards.rs::responses_are_not_cached_and_send_no_referrer |

## Ui/SecurityTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| ui_post_cross_site_is_refused | mapped | f005_setup_and_session.rs::f005_a_cross_site_sign_in_is_refused (419 from PreventRequestForgery: R6) |
| ui_next_must_be_local | difference | R6: no `?next=`; the framework's intended URL is always local |
| ui_pages_send_csp_and_no_store | ported | f005_web_rules.rs::f005_first_load_is_the_root_view_with_the_nonce_meta, f005_every_response_gets_a_fresh_nonce |
| ui_unknown_asset_404 | mapped | f005_sse/shops.rs::f006_us2_as2_old_asset_addresses_are_gone |
| ui_assets_are_immutable_and_hashed | difference | R7: hashed, immutable assets are the Vite build's |
| no_password_in_props_flash_old_input_or_url | ported | f001_secrets_never_leak.rs::f005_no_password_in_props_flash_old_input_or_url |

## Ui/ServerValidationTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| setup_blank_short_and_long_fields_refused_by_the_server | ported | f005_server_validation.rs::f005_setup_blank_short_and_long_fields_refused_by_the_server |
| blank_and_long_fields_refused_by_the_server | mapped | f005_ma/server_checks.rs::f005_blank_and_long_fields_refused_by_the_server; f005_sse/shops.rs::f005_blank_and_long_shop_fields_refused_by_the_server; f005_server_validation.rs::f005_blank_plug_mac_refused_by_the_server |
| blank_sign_in_refused_by_the_server | ported | f005_server_validation.rs::f005_blank_sign_in_refused_by_the_server |

## Ui/SharedPropsTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| every_page_gets_owner_shops_current_shop_and_the_rest | mapped | f005_shared_props_and_errors.rs::f005_every_page_gets_owner_shops_current_shop_banners_and_labels |
| without_a_shop_in_the_route_the_last_shop_opened_is_current | ported | f005_web_rules.rs::f005_without_a_shop_in_the_route_the_last_shop_opened_is_current |
| no_shop_at_all_is_null | ported | f005_web_rules.rs::f005_no_shop_at_all_is_null |
| a_shop_that_does_not_exist_is_the_404_error_page | mapped | f005_shared_props_and_errors.rs::f005_a_shop_that_does_not_exist_is_404 |
| labels_are_sent_once_and_kept_by_the_client | ported | f005_web_rules.rs::f005_labels_are_sent_once_and_kept_by_the_client |
| banner_the_change_history_failed_verification | mapped | f005_shared_props_and_errors.rs::f005_banners_a_broken_history_and_a_refused_account_password |
| banner_storage_running_low_with_the_days_left | mapped | f005_system.rs::f005_as5_1_low_storage_shows_on_the_system_page_and_as_a_banner |
| banner_an_account_whose_password_the_plugs_refused | mapped | f005_shared_props_and_errors.rs::f005_banners_a_broken_history_and_a_refused_account_password |

## Ui/WebMiddlewareTest.php

| PHP test | Kind | Rust / reason |
|---|---|---|
| without_an_owner_every_screen_goes_to_setup | mapped | f005_setup_and_session.rs::f005_as1_1_without_an_owner_every_screen_leads_to_setup |
| without_a_session_get_goes_to_login_with_a_safe_next | difference | R6: no `?next=`; the framework's intended URL (f005_as6_1) |
| an_expired_or_unknown_session_is_no_session | ported | f005_web_rules.rs::f005_an_expired_or_unknown_session_is_no_session |
| a_signed_in_owner_gets_the_page | mapped | f005_sse/shops.rs::f006_us2_as2_the_shop_screens_open_after_sign_in |
| cross_site_writes_are_refused_with_the_error_page | difference | R6: PreventRequestForgery answers 419 (f005_a_cross_site_sign_in_is_refused) |
| the_json_api_does_not_take_the_web_rules | mapped | f005_shared_props_and_errors.rs::f005_the_json_api_does_not_take_the_web_rules |
| the_flash_cookie_is_strict_http_only_and_lives_12_hours | difference | R6: the framework's encrypted session cookie; HttpOnly in f001_api_auth.rs::setup_response_sets_an_http_only_cookie |
| a_flash_message_shows_once | ported | f005_web_rules.rs::f005_a_flash_message_shows_once |
| the_flash_session_is_a_file_in_the_data_directory | difference | R6: sessions live in the framework store |
| a_refused_form_goes_back_with_the_code_and_without_passwords | mapped | f005_setup_and_session.rs::f005_as1_1_mismatched_passwords_go_back_and_make_no_owner |
| old_input_keeps_fields_but_never_passwords | mapped | f005_setup_and_session.rs::f005_as6_2_bad_credentials_one_message_then_rate_limited |
| a_conflict_on_a_patch_gives_its_code_with_303 | mapped | f005_ma/server_checks.rs::f005_as3_inertia_json_writes_are_taken; f005_machines_accounts.rs::f005_as3_2_move_plug_with_confirm_two_audit_entries |
