# A-prime (x86_64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:11:22+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16546 | 16546 | 16546 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 163467264 | 163467264 | 163467264 | 1 |
| idle | pss | bytes | 107978752 | 107978752 | 107978752 | 1 |
| idle | rss | bytes | 110354432 | 110354432 | 110354432 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.385 | 0.385 | 0.385 | 1 |
| program_by_id | latency p50 | ms | 0.255 | 0.255 | 0.255 | 1 |
| program_by_id | latency p95 | ms | 0.297 | 0.297 | 0.297 | 1 |
| program_by_id | latency p99 | ms | 0.34 | 0.34 | 0.34 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387667 | 1387667 | 1387667 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3562.135 | 3562.135 | 3562.135 | 1 |
| programs_all | cpu_ms | ms | 69850 | 69850 | 69850 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 96.996 | 96.996 | 96.996 | 1 |
| programs_all | latency p50 | ms | 65.835 | 65.835 | 65.835 | 1 |
| programs_all | latency p95 | ms | 83.573 | 83.573 | 83.573 | 1 |
| programs_all | latency p99 | ms | 88.116 | 88.116 | 88.116 | 1 |
| programs_all | logical_write_bytes | bytes | 20531867624 | 20531867624 | 20531867624 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.162 | 14.162 | 14.162 | 1 |
| programs_by_service | cpu_ms | ms | 890 | 890 | 890 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 8.39 | 8.39 | 8.39 | 1 |
| programs_by_service | latency p50 | ms | 1.084 | 1.084 | 1.084 | 1 |
| programs_by_service | latency p95 | ms | 1.244 | 1.244 | 1.244 | 1 |
| programs_by_service | latency p99 | ms | 1.379 | 1.379 | 1.379 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311004065 | 311004065 | 311004065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 885.911 | 885.911 | 885.911 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.568 | 0.568 | 0.568 | 1 |
| record_by_id | latency p50 | ms | 0.367 | 0.367 | 0.367 | 1 |
| record_by_id | latency p95 | ms | 0.426 | 0.426 | 0.426 | 1 |
| record_by_id | latency p99 | ms | 0.498 | 0.498 | 0.498 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477101 | 1477101 | 1477101 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2548.748 | 2548.748 | 2548.748 | 1 |
| records_list | cpu_ms | ms | 2440 | 2440 | 2440 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.009 | 5.009 | 5.009 | 1 |
| records_list | latency p50 | ms | 2.611 | 2.611 | 2.611 | 1 |
| records_list | latency p95 | ms | 2.764 | 2.764 | 2.764 | 1 |
| records_list | latency p99 | ms | 2.846 | 2.846 | 2.846 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 377.043 | 377.043 | 377.043 | 1 |
| schedule_add | cpu_ms | ms | 2050 | 2050 | 2050 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.596 | 9.596 | 9.596 | 1 |
| schedule_add | latency p50 | ms | 2.895 | 2.895 | 2.895 | 1 |
| schedule_add | latency p95 | ms | 5.057 | 5.057 | 5.057 | 1 |
| schedule_add | latency p99 | ms | 6.472 | 6.472 | 6.472 | 1 |
| schedule_add | logical_write_bytes | bytes | 1005518092 | 1005518092 | 1005518092 | 1 |
| schedule_add | physical_write_bytes | bytes | 1006006272 | 1006006272 | 1006006272 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 330.431 | 330.431 | 330.431 | 1 |
| schedule_delete | cpu_ms | ms | 1980 | 1980 | 1980 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.587 | 10.587 | 10.587 | 1 |
| schedule_delete | latency p50 | ms | 2.545 | 2.545 | 2.545 | 1 |
| schedule_delete | latency p95 | ms | 4.624 | 4.624 | 4.624 | 1 |
| schedule_delete | latency p99 | ms | 5.354 | 5.354 | 5.354 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1012037198 | 1012037198 | 1012037198 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1014132736 | 1014132736 | 1014132736 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 370.735 | 370.735 | 370.735 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 2.256 | 2.256 | 2.256 | 1 |
| schedules_list | latency p50 | ms | 0.345 | 0.345 | 0.345 | 1 |
| schedules_list | latency p95 | ms | 0.395 | 0.395 | 0.395 | 1 |
| schedules_list | latency p99 | ms | 0.515 | 0.515 | 0.515 | 1 |
| schedules_list | logical_write_bytes | bytes | 13955000 | 13955000 | 13955000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2775.503 | 2775.503 | 2775.503 | 1 |
| startup | data_ready max | ms | 721.857 | 721.857 | 721.857 | 1 |
| startup | data_ready p50 | ms | 711.884 | 711.884 | 711.884 | 1 |
| startup | http_ready max | ms | 73.806 | 73.806 | 73.806 | 1 |
| startup | http_ready p50 | ms | 65.734 | 65.734 | 65.734 | 1 |
| whole_run | cgroup_peak | bytes | 261918720 | 261918720 | 261918720 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 320 | 320 | 320 | 1 |
| whole_run | cpu_ms | ms | 85790 | 85790 | 85790 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 203227136 | 203227136 | 203227136 | 1 |
