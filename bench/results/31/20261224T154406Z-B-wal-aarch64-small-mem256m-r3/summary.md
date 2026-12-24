# B-wal (aarch64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:44:06+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2932736 | 2932736 | 2932736 | 1 |
| idle | cgroup_current | bytes | 168189952 | 168189952 | 168189952 | 1 |
| idle | pss | bytes | 112866304 | 112866304 | 112866304 | 1 |
| idle | rss | bytes | 114606080 | 114606080 | 114606080 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.392 | 0.392 | 0.392 | 1 |
| program_by_id | latency p50 | ms | 0.309 | 0.309 | 0.309 | 1 |
| program_by_id | latency p95 | ms | 0.339 | 0.339 | 0.339 | 1 |
| program_by_id | latency p99 | ms | 0.357 | 0.357 | 0.357 | 1 |
| program_by_id | logical_write_bytes | bytes | 1385161 | 1385161 | 1385161 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3015.357 | 3015.357 | 3015.357 | 1 |
| programs_all | cpu_ms | ms | 57330 | 57330 | 57330 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 81.325 | 81.325 | 81.325 | 1 |
| programs_all | latency p50 | ms | 55.736 | 55.736 | 55.736 | 1 |
| programs_all | latency p95 | ms | 64.154 | 64.154 | 64.154 | 1 |
| programs_all | latency p99 | ms | 68.109 | 68.109 | 68.109 | 1 |
| programs_all | logical_write_bytes | bytes | 20531742672 | 20531742672 | 20531742672 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.947 | 17.947 | 17.947 | 1 |
| programs_by_service | cpu_ms | ms | 1040 | 1040 | 1040 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.704 | 1.704 | 1.704 | 1 |
| programs_by_service | latency p50 | ms | 1.195 | 1.195 | 1.195 | 1 |
| programs_by_service | latency p95 | ms | 1.555 | 1.555 | 1.555 | 1 |
| programs_by_service | latency p99 | ms | 1.639 | 1.639 | 1.639 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311229675 | 311229675 | 311229675 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 790.198 | 790.198 | 790.198 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.542 | 0.542 | 0.542 | 1 |
| record_by_id | latency p50 | ms | 0.383 | 0.383 | 0.383 | 1 |
| record_by_id | latency p95 | ms | 0.475 | 0.475 | 0.475 | 1 |
| record_by_id | latency p99 | ms | 0.499 | 0.499 | 0.499 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477511 | 1477511 | 1477511 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2370.613 | 2370.613 | 2370.613 | 1 |
| records_list | cpu_ms | ms | 1190 | 1190 | 1190 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.583 | 1.583 | 1.583 | 1 |
| records_list | latency p50 | ms | 1.397 | 1.397 | 1.397 | 1 |
| records_list | latency p95 | ms | 1.474 | 1.474 | 1.474 | 1 |
| records_list | latency p99 | ms | 1.5 | 1.5 | 1.5 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 702 | 702 | 702 | 1 |
| schedule_add | cpu_ms | ms | 570 | 570 | 570 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.777 | 5.777 | 5.777 | 1 |
| schedule_add | latency p50 | ms | 1.011 | 1.011 | 1.011 | 1 |
| schedule_add | latency p95 | ms | 1.158 | 1.158 | 1.158 | 1 |
| schedule_add | latency p99 | ms | 1.585 | 1.585 | 1.585 | 1 |
| schedule_add | logical_write_bytes | bytes | 46958628 | 46958628 | 46958628 | 1 |
| schedule_add | physical_write_bytes | bytes | 49504256 | 49504256 | 49504256 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 922.617 | 922.617 | 922.617 | 1 |
| schedule_delete | cpu_ms | ms | 480 | 480 | 480 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.967 | 4.967 | 4.967 | 1 |
| schedule_delete | latency p50 | ms | 0.828 | 0.828 | 0.828 | 1 |
| schedule_delete | latency p95 | ms | 0.998 | 0.998 | 0.998 | 1 |
| schedule_delete | latency p99 | ms | 1.667 | 1.667 | 1.667 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39601420 | 39601420 | 39601420 | 1 |
| schedule_delete | physical_write_bytes | bytes | 43925504 | 43925504 | 43925504 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1128.725 | 1128.725 | 1128.725 | 1 |
| schedules_list | cpu_ms | ms | 180 | 180 | 180 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.557 | 0.557 | 0.557 | 1 |
| schedules_list | latency p50 | ms | 0.379 | 0.379 | 0.379 | 1 |
| schedules_list | latency p95 | ms | 0.416 | 0.416 | 0.416 | 1 |
| schedules_list | latency p99 | ms | 0.439 | 0.439 | 0.439 | 1 |
| schedules_list | logical_write_bytes | bytes | 13331000 | 13331000 | 13331000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2474.697 | 2474.697 | 2474.697 | 1 |
| startup | data_ready max | ms | 1186.677 | 1186.677 | 1186.677 | 1 |
| startup | data_ready p50 | ms | 742.043 | 742.043 | 742.043 | 1 |
| startup | http_ready max | ms | 391.141 | 391.141 | 391.141 | 1 |
| startup | http_ready p50 | ms | 63.148 | 63.148 | 63.148 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 67580 | 67580 | 67580 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 241938432 | 241938432 | 241938432 | 1 |
