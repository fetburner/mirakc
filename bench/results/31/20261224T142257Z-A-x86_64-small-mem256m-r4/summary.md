# A (x86_64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T14:22:58+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 18571 | 18571 | 18571 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 161419264 | 161419264 | 161419264 | 1 |
| idle | pss | bytes | 105823232 | 105823232 | 105823232 | 1 |
| idle | rss | bytes | 108249088 | 108249088 | 108249088 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.442 | 0.442 | 0.442 | 1 |
| program_by_id | latency p50 | ms | 0.108 | 0.108 | 0.108 | 1 |
| program_by_id | latency p95 | ms | 0.137 | 0.137 | 0.137 | 1 |
| program_by_id | latency p99 | ms | 0.161 | 0.161 | 0.161 | 1 |
| program_by_id | logical_write_bytes | bytes | 1378563 | 1378563 | 1378563 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8254.978 | 8254.978 | 8254.978 | 1 |
| programs_all | cpu_ms | ms | 49100 | 49100 | 49100 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 63.852 | 63.852 | 63.852 | 1 |
| programs_all | latency p50 | ms | 49.351 | 49.351 | 49.351 | 1 |
| programs_all | latency p95 | ms | 57.938 | 57.938 | 57.938 | 1 |
| programs_all | latency p99 | ms | 59.631 | 59.631 | 59.631 | 1 |
| programs_all | logical_write_bytes | bytes | 20531872784 | 20531872784 | 20531872784 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.904 | 19.904 | 19.904 | 1 |
| programs_by_service | cpu_ms | ms | 610 | 610 | 610 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.473 | 1.473 | 1.473 | 1 |
| programs_by_service | latency p50 | ms | 0.749 | 0.749 | 0.749 | 1 |
| programs_by_service | latency p95 | ms | 0.834 | 0.834 | 0.834 | 1 |
| programs_by_service | latency p99 | ms | 0.872 | 0.872 | 0.872 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311157360 | 311157360 | 311157360 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1300.159 | 1300.159 | 1300.159 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.451 | 0.451 | 0.451 | 1 |
| record_by_id | latency p50 | ms | 0.175 | 0.175 | 0.175 | 1 |
| record_by_id | latency p95 | ms | 0.21 | 0.21 | 0.21 | 1 |
| record_by_id | latency p99 | ms | 0.225 | 0.225 | 0.225 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484980 | 1484980 | 1484980 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5427.301 | 5427.301 | 5427.301 | 1 |
| records_list | cpu_ms | ms | 4360 | 4360 | 4360 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 10.578 | 10.578 | 10.578 | 1 |
| records_list | latency p50 | ms | 3.987 | 3.987 | 3.987 | 1 |
| records_list | latency p95 | ms | 4.55 | 4.55 | 4.55 | 1 |
| records_list | latency p99 | ms | 4.597 | 4.597 | 4.597 | 1 |
| records_list | logical_write_bytes | bytes | 129046496 | 129046496 | 129046496 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 249.291 | 249.291 | 249.291 | 1 |
| schedule_add | cpu_ms | ms | 1460 | 1460 | 1460 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.615 | 8.615 | 8.615 | 1 |
| schedule_add | latency p50 | ms | 1.816 | 1.816 | 1.816 | 1 |
| schedule_add | latency p95 | ms | 7.958 | 7.958 | 7.958 | 1 |
| schedule_add | latency p99 | ms | 8.233 | 8.233 | 8.233 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003199558 | 1003199558 | 1003199558 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003630592 | 1003630592 | 1003630592 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 302.479 | 302.479 | 302.479 | 1 |
| schedule_delete | cpu_ms | ms | 1430 | 1430 | 1430 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.979 | 6.979 | 6.979 | 1 |
| schedule_delete | latency p50 | ms | 2.895 | 2.895 | 2.895 | 1 |
| schedule_delete | latency p95 | ms | 6.376 | 6.376 | 6.376 | 1 |
| schedule_delete | latency p99 | ms | 6.725 | 6.725 | 6.725 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010043918 | 1010043918 | 1010043918 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012080640 | 1012080640 | 1012080640 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 296.32 | 296.32 | 296.32 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.367 | 0.367 | 0.367 | 1 |
| schedules_list | latency p50 | ms | 0.142 | 0.142 | 0.142 | 1 |
| schedules_list | latency p95 | ms | 0.179 | 0.179 | 0.179 | 1 |
| schedules_list | latency p99 | ms | 0.21 | 0.21 | 0.21 | 1 |
| schedules_list | logical_write_bytes | bytes | 15923000 | 15923000 | 15923000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6419.943 | 6419.943 | 6419.943 | 1 |
| startup | data_ready max | ms | 434.981 | 434.981 | 434.981 | 1 |
| startup | data_ready p50 | ms | 426.802 | 426.802 | 426.802 | 1 |
| startup | http_ready max | ms | 62.691 | 62.691 | 62.691 | 1 |
| startup | http_ready p50 | ms | 57.846 | 57.846 | 57.846 | 1 |
| whole_run | cgroup_peak | bytes | 261763072 | 261763072 | 261763072 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 63170 | 63170 | 63170 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 203440128 | 203440128 | 203440128 | 1 |
