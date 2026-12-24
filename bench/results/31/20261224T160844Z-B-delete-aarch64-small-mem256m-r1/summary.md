# B-delete (aarch64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T16:08:44+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2957312 | 2957312 | 2957312 | 1 |
| idle | cgroup_current | bytes | 164364288 | 164364288 | 164364288 | 1 |
| idle | pss | bytes | 109663232 | 109663232 | 109663232 | 1 |
| idle | rss | bytes | 111403008 | 111403008 | 111403008 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.383 | 0.383 | 0.383 | 1 |
| program_by_id | latency p50 | ms | 0.288 | 0.288 | 0.288 | 1 |
| program_by_id | latency p95 | ms | 0.316 | 0.316 | 0.316 | 1 |
| program_by_id | latency p99 | ms | 0.329 | 0.329 | 0.329 | 1 |
| program_by_id | logical_write_bytes | bytes | 1386239 | 1386239 | 1386239 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3207.291 | 3207.291 | 3207.291 | 1 |
| programs_all | cpu_ms | ms | 57500 | 57500 | 57500 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 72.871 | 72.871 | 72.871 | 1 |
| programs_all | latency p50 | ms | 54.75 | 54.75 | 54.75 | 1 |
| programs_all | latency p95 | ms | 60.981 | 60.981 | 60.981 | 1 |
| programs_all | latency p99 | ms | 63.733 | 63.733 | 63.733 | 1 |
| programs_all | logical_write_bytes | bytes | 20531748456 | 20531748456 | 20531748456 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.174 | 18.174 | 18.174 | 1 |
| programs_by_service | cpu_ms | ms | 900 | 900 | 900 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.496 | 1.496 | 1.496 | 1 |
| programs_by_service | latency p50 | ms | 1.074 | 1.074 | 1.074 | 1 |
| programs_by_service | latency p95 | ms | 1.286 | 1.286 | 1.286 | 1 |
| programs_by_service | latency p99 | ms | 1.338 | 1.338 | 1.338 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311200793 | 311200793 | 311200793 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 886.608 | 886.608 | 886.608 | 1 |
| record_by_id | cpu_ms | ms | 260 | 260 | 260 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.624 | 0.624 | 0.624 | 1 |
| record_by_id | latency p50 | ms | 0.432 | 0.432 | 0.432 | 1 |
| record_by_id | latency p95 | ms | 0.488 | 0.488 | 0.488 | 1 |
| record_by_id | latency p99 | ms | 0.527 | 0.527 | 0.527 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477501 | 1477501 | 1477501 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2211.01 | 2211.01 | 2211.01 | 1 |
| records_list | cpu_ms | ms | 1280 | 1280 | 1280 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.992 | 1.992 | 1.992 | 1 |
| records_list | latency p50 | ms | 1.47 | 1.47 | 1.47 | 1 |
| records_list | latency p95 | ms | 1.575 | 1.575 | 1.575 | 1 |
| records_list | latency p99 | ms | 1.606 | 1.606 | 1.606 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 667.381 | 667.381 | 667.381 | 1 |
| schedule_add | cpu_ms | ms | 840 | 840 | 840 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.916 | 2.916 | 2.916 | 1 |
| schedule_add | latency p50 | ms | 1.842 | 1.842 | 1.842 | 1 |
| schedule_add | latency p95 | ms | 2.229 | 2.229 | 2.229 | 1 |
| schedule_add | latency p99 | ms | 2.46 | 2.46 | 2.46 | 1 |
| schedule_add | logical_write_bytes | bytes | 76498914 | 76498914 | 76498914 | 1 |
| schedule_add | physical_write_bytes | bytes | 82534400 | 82534400 | 82534400 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 526.694 | 526.694 | 526.694 | 1 |
| schedule_delete | cpu_ms | ms | 760 | 760 | 760 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 2.614 | 2.614 | 2.614 | 1 |
| schedule_delete | latency p50 | ms | 1.566 | 1.566 | 1.566 | 1 |
| schedule_delete | latency p95 | ms | 1.97 | 1.97 | 1.97 | 1 |
| schedule_delete | latency p99 | ms | 2.141 | 2.141 | 2.141 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70831908 | 70831908 | 70831908 | 1 |
| schedule_delete | physical_write_bytes | bytes | 79015936 | 79015936 | 79015936 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 609.164 | 609.164 | 609.164 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.545 | 0.545 | 0.545 | 1 |
| schedules_list | latency p50 | ms | 0.366 | 0.366 | 0.366 | 1 |
| schedules_list | latency p95 | ms | 0.401 | 0.401 | 0.401 | 1 |
| schedules_list | latency p99 | ms | 0.425 | 0.425 | 0.425 | 1 |
| schedules_list | logical_write_bytes | bytes | 11379000 | 11379000 | 11379000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2566.825 | 2566.825 | 2566.825 | 1 |
| startup | data_ready max | ms | 484.116 | 484.116 | 484.116 | 1 |
| startup | data_ready p50 | ms | 473.705 | 473.705 | 473.705 | 1 |
| startup | http_ready max | ms | 64.585 | 64.585 | 64.585 | 1 |
| startup | http_ready p50 | ms | 52.065 | 52.065 | 52.065 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 68600 | 68600 | 68600 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 236072960 | 236072960 | 236072960 | 1 |
