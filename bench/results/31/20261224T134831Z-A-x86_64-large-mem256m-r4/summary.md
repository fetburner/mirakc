# A (x86_64-large-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T13:48:31+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1641133 | 1641133 | 1641133 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 241192960 | 241192960 | 241192960 | 1 |
| idle | pss | bytes | 108980224 | 108980224 | 108980224 | 1 |
| idle | rss | bytes | 111427584 | 111427584 | 111427584 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 4.067 | 4.067 | 4.067 | 1 |
| program_by_id | latency p50 | ms | 0.109 | 0.109 | 0.109 | 1 |
| program_by_id | latency p95 | ms | 0.142 | 0.142 | 0.142 | 1 |
| program_by_id | latency p99 | ms | 0.17 | 0.17 | 0.17 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388270 | 1388270 | 1388270 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 7816.832 | 7816.832 | 7816.832 | 1 |
| programs_all | cpu_ms | ms | 50190 | 50190 | 50190 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 68.764 | 68.764 | 68.764 | 1 |
| programs_all | latency p50 | ms | 50.79 | 50.79 | 50.79 | 1 |
| programs_all | latency p95 | ms | 59.325 | 59.325 | 59.325 | 1 |
| programs_all | latency p99 | ms | 61.638 | 61.638 | 61.638 | 1 |
| programs_all | logical_write_bytes | bytes | 20531871336 | 20531871336 | 20531871336 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.16 | 19.16 | 19.16 | 1 |
| programs_by_service | cpu_ms | ms | 640 | 640 | 640 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.453 | 2.453 | 2.453 | 1 |
| programs_by_service | latency p50 | ms | 0.748 | 0.748 | 0.748 | 1 |
| programs_by_service | latency p95 | ms | 0.853 | 0.853 | 0.853 | 1 |
| programs_by_service | latency p99 | ms | 0.921 | 0.921 | 0.921 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311006060 | 311006060 | 311006060 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1299.344 | 1299.344 | 1299.344 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.352 | 0.352 | 0.352 | 1 |
| record_by_id | latency p50 | ms | 0.266 | 0.266 | 0.266 | 1 |
| record_by_id | latency p95 | ms | 0.307 | 0.307 | 0.307 | 1 |
| record_by_id | latency p99 | ms | 0.321 | 0.321 | 0.321 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474816 | 1474816 | 1474816 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3718.864 | 3718.864 | 3718.864 | 1 |
| records_list | cpu_ms | ms | 453770 | 453770 | 453770 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 7300.263 | 7300.263 | 7300.263 | 1 |
| records_list | latency p50 | ms | 707.085 | 707.085 | 707.085 | 1 |
| records_list | latency p95 | ms | 752.514 | 752.514 | 752.514 | 1 |
| records_list | latency p99 | ms | 785.617 | 785.617 | 785.617 | 1 |
| records_list | logical_write_bytes | bytes | 12853659800 | 12853659800 | 12853659800 | 1 |
| records_list | physical_write_bytes | bytes | 31113216 | 31113216 | 31113216 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1.465 | 1.465 | 1.465 | 1 |
| schedule_add | cpu_ms | ms | 3180 | 3180 | 3180 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 15.98 | 15.98 | 15.98 | 1 |
| schedule_add | latency p50 | ms | 11.857 | 11.857 | 11.857 | 1 |
| schedule_add | latency p95 | ms | 15.077 | 15.077 | 15.077 | 1 |
| schedule_add | latency p99 | ms | 15.486 | 15.486 | 15.486 | 1 |
| schedule_add | logical_write_bytes | bytes | 2624512546 | 2624512546 | 2624512546 | 1 |
| schedule_add | physical_write_bytes | bytes | 2625077248 | 2625077248 | 2625077248 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 89.164 | 89.164 | 89.164 | 1 |
| schedule_delete | cpu_ms | ms | 3300 | 3300 | 3300 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 15.242 | 15.242 | 15.242 | 1 |
| schedule_delete | latency p50 | ms | 10.768 | 10.768 | 10.768 | 1 |
| schedule_delete | latency p95 | ms | 14.268 | 14.268 | 14.268 | 1 |
| schedule_delete | latency p99 | ms | 14.865 | 14.865 | 14.865 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2793748564 | 2793748564 | 2793748564 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2795884544 | 2795884544 | 2795884544 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 94.577 | 94.577 | 94.577 | 1 |
| schedules_list | cpu_ms | ms | 3220 | 3220 | 3220 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.531 | 4.531 | 4.531 | 1 |
| schedules_list | latency p50 | ms | 3.614 | 3.614 | 3.614 | 1 |
| schedules_list | latency p95 | ms | 3.671 | 3.671 | 3.671 | 1 |
| schedules_list | latency p99 | ms | 3.738 | 3.738 | 3.738 | 1 |
| schedules_list | logical_write_bytes | bytes | 1322219000 | 1322219000 | 1322219000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 274.921 | 274.921 | 274.921 | 1 |
| startup | data_ready max | ms | 2222.327 | 2222.327 | 2222.327 | 1 |
| startup | data_ready p50 | ms | 1923.207 | 1923.207 | 1923.207 | 1 |
| startup | http_ready max | ms | 65.625 | 65.625 | 65.625 | 1 |
| startup | http_ready p50 | ms | 55.811 | 55.811 | 55.811 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 180 | 180 | 180 | 1 |
| whole_run | cpu_ms | ms | 568140 | 568140 | 568140 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 262905856 | 262905856 | 262905856 | 1 |
