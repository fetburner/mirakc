# A-prime (x86_64-small-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:00:13+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15847 | 15847 | 15847 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 173858816 | 173858816 | 173858816 | 1 |
| idle | pss | bytes | 118379520 | 118379520 | 118379520 | 1 |
| idle | rss | bytes | 120832000 | 120832000 | 120832000 | 1 |
| program_by_id | cpu_ms | ms | 80 | 80 | 80 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.26 | 0.26 | 0.26 | 1 |
| program_by_id | latency p50 | ms | 0.179 | 0.179 | 0.179 | 1 |
| program_by_id | latency p95 | ms | 0.239 | 0.239 | 0.239 | 1 |
| program_by_id | latency p99 | ms | 0.248 | 0.248 | 0.248 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4806.008 | 4806.008 | 4806.008 | 1 |
| programs_all | cpu_ms | ms | 52410 | 52410 | 52410 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 73.197 | 73.197 | 73.197 | 1 |
| programs_all | latency p50 | ms | 50.046 | 50.046 | 50.046 | 1 |
| programs_all | latency p95 | ms | 59.73 | 59.73 | 59.73 | 1 |
| programs_all | latency p99 | ms | 61.548 | 61.548 | 61.548 | 1 |
| programs_all | logical_write_bytes | bytes | 20531807616 | 20531807616 | 20531807616 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.263 | 19.263 | 19.263 | 1 |
| programs_by_service | cpu_ms | ms | 600 | 600 | 600 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.989 | 0.989 | 0.989 | 1 |
| programs_by_service | latency p50 | ms | 0.747 | 0.747 | 0.747 | 1 |
| programs_by_service | latency p95 | ms | 0.85 | 0.85 | 0.85 | 1 |
| programs_by_service | latency p99 | ms | 0.899 | 0.899 | 0.899 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1301.055 | 1301.055 | 1301.055 | 1 |
| record_by_id | cpu_ms | ms | 140 | 140 | 140 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.327 | 0.327 | 0.327 | 1 |
| record_by_id | latency p50 | ms | 0.264 | 0.264 | 0.264 | 1 |
| record_by_id | latency p95 | ms | 0.299 | 0.299 | 0.299 | 1 |
| record_by_id | latency p99 | ms | 0.307 | 0.307 | 0.307 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485275 | 1485275 | 1485275 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3565.186 | 3565.186 | 3565.186 | 1 |
| records_list | cpu_ms | ms | 1950 | 1950 | 1950 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.392 | 2.392 | 2.392 | 1 |
| records_list | latency p50 | ms | 2.08 | 2.08 | 2.08 | 1 |
| records_list | latency p95 | ms | 2.136 | 2.136 | 2.136 | 1 |
| records_list | latency p99 | ms | 2.179 | 2.179 | 2.179 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 475.336 | 475.336 | 475.336 | 1 |
| schedule_add | cpu_ms | ms | 1440 | 1440 | 1440 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 199.053 | 199.053 | 199.053 | 1 |
| schedule_add | latency p50 | ms | 3.873 | 3.873 | 3.873 | 1 |
| schedule_add | latency p95 | ms | 9.761 | 9.761 | 9.761 | 1 |
| schedule_add | latency p99 | ms | 9.924 | 9.924 | 9.924 | 1 |
| schedule_add | logical_write_bytes | bytes | 1023785912 | 1023785912 | 1023785912 | 1 |
| schedule_add | physical_write_bytes | bytes | 1024270336 | 1024270336 | 1024270336 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 229.7 | 229.7 | 229.7 | 1 |
| schedule_delete | cpu_ms | ms | 1430 | 1430 | 1430 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 32.184 | 32.184 | 32.184 | 1 |
| schedule_delete | latency p50 | ms | 3.795 | 3.795 | 3.795 | 1 |
| schedule_delete | latency p95 | ms | 9.646 | 9.646 | 9.646 | 1 |
| schedule_delete | latency p99 | ms | 9.884 | 9.884 | 9.884 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1030319210 | 1030319210 | 1030319210 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1032417280 | 1032417280 | 1032417280 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 270.579 | 270.579 | 270.579 | 1 |
| schedules_list | cpu_ms | ms | 100 | 100 | 100 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.326 | 0.326 | 0.326 | 1 |
| schedules_list | latency p50 | ms | 0.207 | 0.207 | 0.207 | 1 |
| schedules_list | latency p95 | ms | 0.271 | 0.271 | 0.271 | 1 |
| schedules_list | latency p99 | ms | 0.281 | 0.281 | 0.281 | 1 |
| schedules_list | logical_write_bytes | bytes | 13196000 | 13196000 | 13196000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4253.13 | 4253.13 | 4253.13 | 1 |
| startup | data_ready max | ms | 777.432 | 777.432 | 777.432 | 1 |
| startup | data_ready p50 | ms | 589.807 | 589.807 | 589.807 | 1 |
| startup | http_ready max | ms | 290.548 | 290.548 | 290.548 | 1 |
| startup | http_ready p50 | ms | 60.295 | 60.295 | 60.295 | 1 |
| whole_run | cgroup_peak | bytes | 288731136 | 288731136 | 288731136 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 64590 | 64590 | 64590 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 230518784 | 230518784 | 230518784 | 1 |
