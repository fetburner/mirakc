# B-delete (x86_64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:15:58+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2961408 | 2961408 | 2961408 | 1 |
| idle | cgroup_current | bytes | 167698432 | 167698432 | 167698432 | 1 |
| idle | pss | bytes | 112487424 | 112487424 | 112487424 | 1 |
| idle | rss | bytes | 115032064 | 115032064 | 115032064 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.312 | 0.312 | 0.312 | 1 |
| program_by_id | latency p50 | ms | 0.241 | 0.241 | 0.241 | 1 |
| program_by_id | latency p95 | ms | 0.271 | 0.271 | 0.271 | 1 |
| program_by_id | latency p99 | ms | 0.284 | 0.284 | 0.284 | 1 |
| program_by_id | logical_write_bytes | bytes | 1386649 | 1386649 | 1386649 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3865.378 | 3865.378 | 3865.378 | 1 |
| programs_all | cpu_ms | ms | 66260 | 66260 | 66260 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 82.741 | 82.741 | 82.741 | 1 |
| programs_all | latency p50 | ms | 65.218 | 65.218 | 65.218 | 1 |
| programs_all | latency p95 | ms | 74.616 | 74.616 | 74.616 | 1 |
| programs_all | latency p99 | ms | 77.441 | 77.441 | 77.441 | 1 |
| programs_all | logical_write_bytes | bytes | 20531863968 | 20531863968 | 20531863968 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.826 | 14.826 | 14.826 | 1 |
| programs_by_service | cpu_ms | ms | 890 | 890 | 890 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 5.936 | 5.936 | 5.936 | 1 |
| programs_by_service | latency p50 | ms | 1.042 | 1.042 | 1.042 | 1 |
| programs_by_service | latency p95 | ms | 1.159 | 1.159 | 1.159 | 1 |
| programs_by_service | latency p99 | ms | 1.201 | 1.201 | 1.201 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310958874 | 310958874 | 310958874 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 932.592 | 932.592 | 932.592 | 1 |
| record_by_id | cpu_ms | ms | 180 | 180 | 180 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.45 | 0.45 | 0.45 | 1 |
| record_by_id | latency p50 | ms | 0.317 | 0.317 | 0.317 | 1 |
| record_by_id | latency p95 | ms | 0.355 | 0.355 | 0.355 | 1 |
| record_by_id | latency p99 | ms | 0.375 | 0.375 | 0.375 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477189 | 1477189 | 1477189 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2964.084 | 2964.084 | 2964.084 | 1 |
| records_list | cpu_ms | ms | 1140 | 1140 | 1140 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.319 | 3.319 | 3.319 | 1 |
| records_list | latency p50 | ms | 1.272 | 1.272 | 1.272 | 1 |
| records_list | latency p95 | ms | 1.355 | 1.355 | 1.355 | 1 |
| records_list | latency p99 | ms | 1.414 | 1.414 | 1.414 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 773.552 | 773.552 | 773.552 | 1 |
| schedule_add | cpu_ms | ms | 620 | 620 | 620 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.727 | 3.727 | 3.727 | 1 |
| schedule_add | latency p50 | ms | 1.459 | 1.459 | 1.459 | 1 |
| schedule_add | latency p95 | ms | 1.668 | 1.668 | 1.668 | 1 |
| schedule_add | latency p99 | ms | 1.905 | 1.905 | 1.905 | 1 |
| schedule_add | logical_write_bytes | bytes | 76616009 | 76616009 | 76616009 | 1 |
| schedule_add | physical_write_bytes | bytes | 85311488 | 85311488 | 85311488 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 669.104 | 669.104 | 669.104 | 1 |
| schedule_delete | cpu_ms | ms | 570 | 570 | 570 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.022 | 3.022 | 3.022 | 1 |
| schedule_delete | latency p50 | ms | 1.269 | 1.269 | 1.269 | 1 |
| schedule_delete | latency p95 | ms | 1.483 | 1.483 | 1.483 | 1 |
| schedule_delete | latency p99 | ms | 1.843 | 1.843 | 1.843 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70720388 | 70720388 | 70720388 | 1 |
| schedule_delete | physical_write_bytes | bytes | 81117184 | 81117184 | 81117184 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 762.715 | 762.715 | 762.715 | 1 |
| schedules_list | cpu_ms | ms | 100 | 100 | 100 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.773 | 0.773 | 0.773 | 1 |
| schedules_list | latency p50 | ms | 0.232 | 0.232 | 0.232 | 1 |
| schedules_list | latency p95 | ms | 0.31 | 0.31 | 0.31 | 1 |
| schedules_list | latency p99 | ms | 0.325 | 0.325 | 0.325 | 1 |
| schedules_list | logical_write_bytes | bytes | 13955000 | 13955000 | 13955000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3761.024 | 3761.024 | 3761.024 | 1 |
| startup | data_ready max | ms | 558.859 | 558.859 | 558.859 | 1 |
| startup | data_ready p50 | ms | 546.446 | 546.446 | 546.446 | 1 |
| startup | http_ready max | ms | 68.548 | 68.548 | 68.548 | 1 |
| startup | http_ready p50 | ms | 63.486 | 63.486 | 63.486 | 1 |
| whole_run | cgroup_peak | bytes | 259203072 | 259203072 | 259203072 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 77400 | 77400 | 77400 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 201416704 | 201416704 | 201416704 | 1 |
