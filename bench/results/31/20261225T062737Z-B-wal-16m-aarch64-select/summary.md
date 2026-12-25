# B-wal-16m (aarch64-select)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:27:37+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 25423872 | 25423872 | 25423872 | 1 |
| idle | cgroup_current | bytes | 243179520 | 243179520 | 243179520 | 1 |
| idle | pss | bytes | 132600832 | 132600832 | 132600832 | 1 |
| idle | rss | bytes | 134340608 | 134340608 | 134340608 | 1 |
| program_by_id | cpu_ms | ms | 0 | 0 | 0 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.204 | 0.204 | 0.204 | 1 |
| program_by_id | latency p50 | ms | 0.08 | 0.08 | 0.08 | 1 |
| program_by_id | latency p95 | ms | 0.088 | 0.088 | 0.088 | 1 |
| program_by_id | latency p99 | ms | 0.104 | 0.104 | 0.104 | 1 |
| program_by_id | logical_write_bytes | bytes | 274044 | 274044 | 274044 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 200 | 200 | 200 | 1 |
| program_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_operations | operations | 200 | 200 | 200 | 1 |
| program_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| program_by_id | syscall_stat | calls | 0 | 0 | 0 | 1 |
| program_by_id | throughput | requests/s | 11493.318 | 11493.318 | 11493.318 | 1 |
| programs_all | cpu_ms | ms | 8620 | 8620 | 8620 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.887 | 66.887 | 66.887 | 1 |
| programs_all | latency p50 | ms | 41.714 | 41.714 | 41.714 | 1 |
| programs_all | latency p95 | ms | 43.189 | 43.189 | 43.189 | 1 |
| programs_all | latency p99 | ms | 58.199 | 58.199 | 58.199 | 1 |
| programs_all | logical_write_bytes | bytes | 4106329184 | 4106329184 | 4106329184 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 200 | 200 | 200 | 1 |
| programs_all | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_operations | operations | 200 | 200 | 200 | 1 |
| programs_all | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_all | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_all | throughput | requests/s | 23.668 | 23.668 | 23.668 | 1 |
| programs_by_service | cpu_ms | ms | 90 | 90 | 90 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.719 | 0.719 | 0.719 | 1 |
| programs_by_service | latency p50 | ms | 0.538 | 0.538 | 0.538 | 1 |
| programs_by_service | latency p95 | ms | 0.607 | 0.607 | 0.607 | 1 |
| programs_by_service | latency p99 | ms | 0.648 | 0.648 | 0.648 | 1 |
| programs_by_service | logical_write_bytes | bytes | 62171037 | 62171037 | 62171037 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 200 | 200 | 200 | 1 |
| programs_by_service | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_open | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_operations | operations | 200 | 200 | 200 | 1 |
| programs_by_service | syscall_rename | calls | 0 | 0 | 0 | 1 |
| programs_by_service | syscall_stat | calls | 0 | 0 | 0 | 1 |
| programs_by_service | throughput | requests/s | 1826.592 | 1826.592 | 1826.592 | 1 |
| record_by_id | cpu_ms | ms | 20 | 20 | 20 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.391 | 0.391 | 0.391 | 1 |
| record_by_id | latency p50 | ms | 0.118 | 0.118 | 0.118 | 1 |
| record_by_id | latency p95 | ms | 0.132 | 0.132 | 0.132 | 1 |
| record_by_id | latency p99 | ms | 0.23 | 0.23 | 0.23 | 1 |
| record_by_id | logical_write_bytes | bytes | 294021 | 294021 | 294021 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 200 | 200 | 200 | 1 |
| record_by_id | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_open | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_operations | operations | 200 | 200 | 200 | 1 |
| record_by_id | syscall_rename | calls | 0 | 0 | 0 | 1 |
| record_by_id | syscall_stat | calls | 383 | 383 | 383 | 1 |
| record_by_id | throughput | requests/s | 7772.964 | 7772.964 | 7772.964 | 1 |
| records_list | cpu_ms | ms | 16840 | 16840 | 16840 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 86.829 | 86.829 | 86.829 | 1 |
| records_list | latency p50 | ms | 84.475 | 84.475 | 84.475 | 1 |
| records_list | latency p95 | ms | 86.235 | 86.235 | 86.235 | 1 |
| records_list | latency p99 | ms | 86.673 | 86.673 | 86.673 | 1 |
| records_list | logical_write_bytes | bytes | 2548728600 | 2548728600 | 2548728600 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 200 | 200 | 200 | 1 |
| records_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_operations | operations | 200 | 200 | 200 | 1 |
| records_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| records_list | syscall_stat | calls | 3770400 | 3770400 | 3770400 | 1 |
| records_list | throughput | requests/s | 11.838 | 11.838 | 11.838 | 1 |
| schedule_add | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | file_write_bytes | bytes | 10136672 | 10136672 | 10136672 | 1 |
| schedule_add | latency max | ms | 3.699 | 3.699 | 3.699 | 1 |
| schedule_add | latency p50 | ms | 0.347 | 0.347 | 0.347 | 1 |
| schedule_add | latency p95 | ms | 0.483 | 0.483 | 0.483 | 1 |
| schedule_add | latency p99 | ms | 0.693 | 0.693 | 0.693 | 1 |
| schedule_add | logical_write_bytes | bytes | 10593227 | 10593227 | 10593227 | 1 |
| schedule_add | physical_write_bytes | bytes | 13717504 | 13717504 | 13717504 | 1 |
| schedule_add | requests | requests | 200 | 200 | 200 | 1 |
| schedule_add | syscall_fsync | calls | 206 | 206 | 206 | 1 |
| schedule_add | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_operations | operations | 200 | 200 | 200 | 1 |
| schedule_add | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_add | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_add | throughput | requests/s | 2398.476 | 2398.476 | 2398.476 | 1 |
| schedule_delete | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | file_write_bytes | bytes | 10453656 | 10453656 | 10453656 | 1 |
| schedule_delete | latency max | ms | 4.767 | 4.767 | 4.767 | 1 |
| schedule_delete | latency p50 | ms | 0.282 | 0.282 | 0.282 | 1 |
| schedule_delete | latency p95 | ms | 0.443 | 0.443 | 0.443 | 1 |
| schedule_delete | latency p99 | ms | 0.683 | 0.683 | 0.683 | 1 |
| schedule_delete | logical_write_bytes | bytes | 10500828 | 10500828 | 10500828 | 1 |
| schedule_delete | physical_write_bytes | bytes | 14532608 | 14532608 | 14532608 | 1 |
| schedule_delete | requests | requests | 300 | 300 | 300 | 1 |
| schedule_delete | syscall_fsync | calls | 306 | 306 | 306 | 1 |
| schedule_delete | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_operations | operations | 300 | 300 | 300 | 1 |
| schedule_delete | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedule_delete | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedule_delete | throughput | requests/s | 2848.743 | 2848.743 | 2848.743 | 1 |
| schedules_list | cpu_ms | ms | 460 | 460 | 460 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | file_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 2.98 | 2.98 | 2.98 | 1 |
| schedules_list | latency p50 | ms | 2.475 | 2.475 | 2.475 | 1 |
| schedules_list | latency p95 | ms | 2.51 | 2.51 | 2.51 | 1 |
| schedules_list | latency p99 | ms | 2.565 | 2.565 | 2.565 | 1 |
| schedules_list | logical_write_bytes | bytes | 258132400 | 258132400 | 258132400 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 200 | 200 | 200 | 1 |
| schedules_list | syscall_fsync | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_open | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_operations | operations | 200 | 200 | 200 | 1 |
| schedules_list | syscall_rename | calls | 0 | 0 | 0 | 1 |
| schedules_list | syscall_stat | calls | 0 | 0 | 0 | 1 |
| schedules_list | throughput | requests/s | 400.898 | 400.898 | 400.898 | 1 |
| startup | data_ready max | ms | 498.951 | 498.951 | 498.951 | 1 |
| startup | data_ready p50 | ms | 498.396 | 498.396 | 498.396 | 1 |
| startup | file_write_bytes | bytes | 25140264 | 25140264 | 25140264 | 1 |
| startup | http_ready max | ms | 48.333 | 48.333 | 48.333 | 1 |
| startup | http_ready p50 | ms | 46.864 | 46.864 | 46.864 | 1 |
| startup | syscall_fsync | calls | 109 | 109 | 109 | 1 |
| startup | syscall_open | calls | 119 | 119 | 119 | 1 |
| startup | syscall_operations | operations | 1 | 1 | 1 | 1 |
| startup | syscall_rename | calls | 3 | 3 | 3 | 1 |
| startup | syscall_stat | calls | 11162 | 11162 | 11162 | 1 |
| whole_run | cgroup_peak | bytes | 379572224 | 379572224 | 379572224 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 160 | 160 | 160 | 1 |
| whole_run | cpu_ms | ms | 39890 | 39890 | 39890 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 264867840 | 264867840 | 264867840 | 1 |
