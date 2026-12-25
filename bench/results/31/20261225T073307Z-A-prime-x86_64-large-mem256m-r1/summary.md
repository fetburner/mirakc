# A-prime (x86_64-large-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:33:07+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1614025 | 1614025 | 1614025 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 242216960 | 242216960 | 242216960 | 1 |
| idle | pss | bytes | 141332480 | 141332480 | 141332480 | 1 |
| idle | rss | bytes | 143781888 | 143781888 | 143781888 | 1 |
| program_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 3.508 | 3.508 | 3.508 | 1 |
| program_by_id | latency p50 | ms | 0.172 | 0.172 | 0.172 | 1 |
| program_by_id | latency p95 | ms | 0.224 | 0.224 | 0.224 | 1 |
| program_by_id | latency p99 | ms | 0.243 | 0.243 | 0.243 | 1 |
| program_by_id | logical_write_bytes | bytes | 1389130 | 1389130 | 1389130 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 5087.496 | 5087.496 | 5087.496 | 1 |
| programs_all | cpu_ms | ms | 52560 | 52560 | 52560 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 65.945 | 65.945 | 65.945 | 1 |
| programs_all | latency p50 | ms | 49.946 | 49.946 | 49.946 | 1 |
| programs_all | latency p95 | ms | 58.103 | 58.103 | 58.103 | 1 |
| programs_all | latency p99 | ms | 60.921 | 60.921 | 60.921 | 1 |
| programs_all | logical_write_bytes | bytes | 20531813952 | 20531813952 | 20531813952 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.129 | 19.129 | 19.129 | 1 |
| programs_by_service | cpu_ms | ms | 620 | 620 | 620 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.061 | 1.061 | 1.061 | 1 |
| programs_by_service | latency p50 | ms | 0.755 | 0.755 | 0.755 | 1 |
| programs_by_service | latency p95 | ms | 0.863 | 0.863 | 0.863 | 1 |
| programs_by_service | latency p99 | ms | 0.91 | 0.91 | 0.91 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310964273 | 310964273 | 310964273 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1285.043 | 1285.043 | 1285.043 | 1 |
| record_by_id | cpu_ms | ms | 160 | 160 | 160 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.836 | 1.836 | 1.836 | 1 |
| record_by_id | latency p50 | ms | 0.381 | 0.381 | 0.381 | 1 |
| record_by_id | latency p95 | ms | 0.458 | 0.458 | 0.458 | 1 |
| record_by_id | latency p99 | ms | 0.544 | 0.544 | 0.544 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473552 | 1473552 | 1473552 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2639.095 | 2639.095 | 2639.095 | 1 |
| records_list | cpu_ms | ms | 278960 | 278960 | 278960 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2530.765 | 2530.765 | 2530.765 | 1 |
| records_list | latency p50 | ms | 1058.745 | 1058.745 | 1058.745 | 1 |
| records_list | latency p95 | ms | 1345.306 | 1345.306 | 1345.306 | 1 |
| records_list | latency p99 | ms | 1783.467 | 1783.467 | 1783.467 | 1 |
| records_list | logical_write_bytes | bytes | 12773830000 | 12773830000 | 12773830000 | 1 |
| records_list | physical_write_bytes | bytes | 30810112 | 30810112 | 30810112 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.909 | 0.909 | 0.909 | 1 |
| schedule_add | cpu_ms | ms | 3320 | 3320 | 3320 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 221.445 | 221.445 | 221.445 | 1 |
| schedule_add | latency p50 | ms | 9.882 | 9.882 | 9.882 | 1 |
| schedule_add | latency p95 | ms | 15.641 | 15.641 | 15.641 | 1 |
| schedule_add | latency p99 | ms | 21.586 | 21.586 | 21.586 | 1 |
| schedule_add | logical_write_bytes | bytes | 2608682797 | 2608682797 | 2608682797 | 1 |
| schedule_add | physical_write_bytes | bytes | 2609156096 | 2609156096 | 2609156096 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 93.023 | 93.023 | 93.023 | 1 |
| schedule_delete | cpu_ms | ms | 3490 | 3490 | 3490 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 32.062 | 32.062 | 32.062 | 1 |
| schedule_delete | latency p50 | ms | 9.854 | 9.854 | 9.854 | 1 |
| schedule_delete | latency p95 | ms | 14.984 | 14.984 | 14.984 | 1 |
| schedule_delete | latency p99 | ms | 19.808 | 19.808 | 19.808 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2775251138 | 2775251138 | 2775251138 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2777337856 | 2777337856 | 2777337856 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 106.686 | 106.686 | 106.686 | 1 |
| schedules_list | cpu_ms | ms | 2480 | 2480 | 2480 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 3.906 | 3.906 | 3.906 | 1 |
| schedules_list | latency p50 | ms | 2.761 | 2.761 | 2.761 | 1 |
| schedules_list | latency p95 | ms | 2.85 | 2.85 | 2.85 | 1 |
| schedules_list | latency p99 | ms | 2.94 | 2.94 | 2.94 | 1 |
| schedules_list | logical_write_bytes | bytes | 1295385000 | 1295385000 | 1295385000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 360.439 | 360.439 | 360.439 | 1 |
| startup | data_ready max | ms | 7748.359 | 7748.359 | 7748.359 | 1 |
| startup | data_ready p50 | ms | 3876.283 | 3876.283 | 3876.283 | 1 |
| startup | http_ready max | ms | 139.701 | 139.701 | 139.701 | 1 |
| startup | http_ready p50 | ms | 63.579 | 63.579 | 63.579 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 378110 | 378110 | 378110 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 231710720 | 231710720 | 231710720 | 1 |
