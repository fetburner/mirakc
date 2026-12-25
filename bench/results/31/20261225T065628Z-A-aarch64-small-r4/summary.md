# A (aarch64-small-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:56:28+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15850 | 15850 | 15850 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 168615936 | 168615936 | 168615936 | 1 |
| idle | pss | bytes | 113736704 | 113736704 | 113736704 | 1 |
| idle | rss | bytes | 115412992 | 115412992 | 115412992 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.491 | 0.491 | 0.491 | 1 |
| program_by_id | latency p50 | ms | 0.303 | 0.303 | 0.303 | 1 |
| program_by_id | latency p95 | ms | 0.336 | 0.336 | 0.336 | 1 |
| program_by_id | latency p99 | ms | 0.347 | 0.347 | 0.347 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3050.807 | 3050.807 | 3050.807 | 1 |
| programs_all | cpu_ms | ms | 56330 | 56330 | 56330 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 69.549 | 69.549 | 69.549 | 1 |
| programs_all | latency p50 | ms | 53.416 | 53.416 | 53.416 | 1 |
| programs_all | latency p95 | ms | 59.226 | 59.226 | 59.226 | 1 |
| programs_all | latency p99 | ms | 61.897 | 61.897 | 61.897 | 1 |
| programs_all | logical_write_bytes | bytes | 20531742416 | 20531742416 | 20531742416 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.585 | 18.585 | 18.585 | 1 |
| programs_by_service | cpu_ms | ms | 860 | 860 | 860 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.711 | 3.711 | 3.711 | 1 |
| programs_by_service | latency p50 | ms | 1.055 | 1.055 | 1.055 | 1 |
| programs_by_service | latency p95 | ms | 1.228 | 1.228 | 1.228 | 1 |
| programs_by_service | latency p99 | ms | 1.296 | 1.296 | 1.296 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745856 | 310745856 | 310745856 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 909.589 | 909.589 | 909.589 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.547 | 0.547 | 0.547 | 1 |
| record_by_id | latency p50 | ms | 0.387 | 0.387 | 0.387 | 1 |
| record_by_id | latency p95 | ms | 0.444 | 0.444 | 0.444 | 1 |
| record_by_id | latency p99 | ms | 0.466 | 0.466 | 0.466 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485251 | 1485251 | 1485251 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2419.708 | 2419.708 | 2419.708 | 1 |
| records_list | cpu_ms | ms | 4790 | 4790 | 4790 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.771 | 6.771 | 6.771 | 1 |
| records_list | latency p50 | ms | 5.039 | 5.039 | 5.039 | 1 |
| records_list | latency p95 | ms | 5.277 | 5.277 | 5.277 | 1 |
| records_list | latency p99 | ms | 5.924 | 5.924 | 5.924 | 1 |
| records_list | logical_write_bytes | bytes | 129047880 | 129047880 | 129047880 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 196.528 | 196.528 | 196.528 | 1 |
| schedule_add | cpu_ms | ms | 2060 | 2060 | 2060 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.118 | 9.118 | 9.118 | 1 |
| schedule_add | latency p50 | ms | 2.902 | 2.902 | 2.902 | 1 |
| schedule_add | latency p95 | ms | 5.893 | 5.893 | 5.893 | 1 |
| schedule_add | latency p99 | ms | 6.414 | 6.414 | 6.414 | 1 |
| schedule_add | logical_write_bytes | bytes | 1023072526 | 1023072526 | 1023072526 | 1 |
| schedule_add | physical_write_bytes | bytes | 1023533056 | 1023533056 | 1023533056 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 314.838 | 314.838 | 314.838 | 1 |
| schedule_delete | cpu_ms | ms | 2070 | 2070 | 2070 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.873 | 9.873 | 9.873 | 1 |
| schedule_delete | latency p50 | ms | 2.707 | 2.707 | 2.707 | 1 |
| schedule_delete | latency p95 | ms | 5.961 | 5.961 | 5.961 | 1 |
| schedule_delete | latency p99 | ms | 6.364 | 6.364 | 6.364 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1029353081 | 1029353081 | 1029353081 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1031442432 | 1031442432 | 1031442432 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 337.201 | 337.201 | 337.201 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.451 | 0.451 | 0.451 | 1 |
| schedules_list | latency p50 | ms | 0.354 | 0.354 | 0.354 | 1 |
| schedules_list | latency p95 | ms | 0.394 | 0.394 | 0.394 | 1 |
| schedules_list | latency p99 | ms | 0.409 | 0.409 | 0.409 | 1 |
| schedules_list | logical_write_bytes | bytes | 13199000 | 13199000 | 13199000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2630.82 | 2630.82 | 2630.82 | 1 |
| startup | data_ready max | ms | 521.041 | 521.041 | 521.041 | 1 |
| startup | data_ready p50 | ms | 514.768 | 514.768 | 514.768 | 1 |
| startup | http_ready max | ms | 64.087 | 64.087 | 64.087 | 1 |
| startup | http_ready p50 | ms | 52.385 | 52.385 | 52.385 | 1 |
| whole_run | cgroup_peak | bytes | 286683136 | 286683136 | 286683136 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 73380 | 73380 | 73380 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 228048896 | 228048896 | 228048896 | 1 |
