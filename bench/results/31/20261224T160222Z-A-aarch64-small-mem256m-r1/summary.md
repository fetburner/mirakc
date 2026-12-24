# A (aarch64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T16:02:22+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 14040 | 14040 | 14040 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 161845248 | 161845248 | 161845248 | 1 |
| idle | pss | bytes | 106597376 | 106597376 | 106597376 | 1 |
| idle | rss | bytes | 108273664 | 108273664 | 108273664 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.456 | 0.456 | 0.456 | 1 |
| program_by_id | latency p50 | ms | 0.296 | 0.296 | 0.296 | 1 |
| program_by_id | latency p95 | ms | 0.333 | 0.333 | 0.333 | 1 |
| program_by_id | latency p99 | ms | 0.349 | 0.349 | 0.349 | 1 |
| program_by_id | logical_write_bytes | bytes | 1386239 | 1386239 | 1386239 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3163.45 | 3163.45 | 3163.45 | 1 |
| programs_all | cpu_ms | ms | 55110 | 55110 | 55110 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 64.872 | 64.872 | 64.872 | 1 |
| programs_all | latency p50 | ms | 52.846 | 52.846 | 52.846 | 1 |
| programs_all | latency p95 | ms | 58.758 | 58.758 | 58.758 | 1 |
| programs_all | latency p99 | ms | 61.431 | 61.431 | 61.431 | 1 |
| programs_all | logical_write_bytes | bytes | 20531747600 | 20531747600 | 20531747600 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.841 | 18.841 | 18.841 | 1 |
| programs_by_service | cpu_ms | ms | 790 | 790 | 790 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.512 | 1.512 | 1.512 | 1 |
| programs_by_service | latency p50 | ms | 0.975 | 0.975 | 0.975 | 1 |
| programs_by_service | latency p95 | ms | 1.09 | 1.09 | 1.09 | 1 |
| programs_by_service | latency p99 | ms | 1.17 | 1.17 | 1.17 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311200793 | 311200793 | 311200793 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 985.667 | 985.667 | 985.667 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.649 | 0.649 | 0.649 | 1 |
| record_by_id | latency p50 | ms | 0.417 | 0.417 | 0.417 | 1 |
| record_by_id | latency p95 | ms | 0.467 | 0.467 | 0.467 | 1 |
| record_by_id | latency p99 | ms | 0.491 | 0.491 | 0.491 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477493 | 1477493 | 1477493 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2269.916 | 2269.916 | 2269.916 | 1 |
| records_list | cpu_ms | ms | 4630 | 4630 | 4630 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.753 | 5.753 | 5.753 | 1 |
| records_list | latency p50 | ms | 4.876 | 4.876 | 4.876 | 1 |
| records_list | latency p95 | ms | 5.279 | 5.279 | 5.279 | 1 |
| records_list | latency p99 | ms | 5.468 | 5.468 | 5.468 | 1 |
| records_list | logical_write_bytes | bytes | 129047880 | 129047880 | 129047880 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 202.86 | 202.86 | 202.86 | 1 |
| schedule_add | cpu_ms | ms | 1980 | 1980 | 1980 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.717 | 8.717 | 8.717 | 1 |
| schedule_add | latency p50 | ms | 2.76 | 2.76 | 2.76 | 1 |
| schedule_add | latency p95 | ms | 6.097 | 6.097 | 6.097 | 1 |
| schedule_add | latency p99 | ms | 6.592 | 6.592 | 6.592 | 1 |
| schedule_add | logical_write_bytes | bytes | 1017660795 | 1017660795 | 1017660795 | 1 |
| schedule_add | physical_write_bytes | bytes | 1018146816 | 1018146816 | 1018146816 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 322.743 | 322.743 | 322.743 | 1 |
| schedule_delete | cpu_ms | ms | 2140 | 2140 | 2140 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 8.967 | 8.967 | 8.967 | 1 |
| schedule_delete | latency p50 | ms | 2.737 | 2.737 | 2.737 | 1 |
| schedule_delete | latency p95 | ms | 5.917 | 5.917 | 5.917 | 1 |
| schedule_delete | latency p99 | ms | 6.603 | 6.603 | 6.603 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1023977006 | 1023977006 | 1023977006 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1026068480 | 1026068480 | 1026068480 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 335.736 | 335.736 | 335.736 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.41 | 0.41 | 0.41 | 1 |
| schedules_list | latency p50 | ms | 0.325 | 0.325 | 0.325 | 1 |
| schedules_list | latency p95 | ms | 0.363 | 0.363 | 0.363 | 1 |
| schedules_list | latency p99 | ms | 0.378 | 0.378 | 0.378 | 1 |
| schedules_list | logical_write_bytes | bytes | 11379000 | 11379000 | 11379000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2866.288 | 2866.288 | 2866.288 | 1 |
| startup | data_ready max | ms | 509.209 | 509.209 | 509.209 | 1 |
| startup | data_ready p50 | ms | 491.961 | 491.961 | 491.961 | 1 |
| startup | http_ready max | ms | 65.79 | 65.79 | 65.79 | 1 |
| startup | http_ready p50 | ms | 48.803 | 48.803 | 48.803 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 71810 | 71810 | 71810 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 227639296 | 227639296 | 227639296 | 1 |
