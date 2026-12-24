# A-prime (x86_64-large-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T13:08:53+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1603662 | 1603662 | 1603662 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 288854016 | 288854016 | 288854016 | 1 |
| idle | pss | bytes | 146455552 | 146455552 | 146455552 | 1 |
| idle | rss | bytes | 148905984 | 148905984 | 148905984 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 4.202 | 4.202 | 4.202 | 1 |
| program_by_id | latency p50 | ms | 0.189 | 0.189 | 0.189 | 1 |
| program_by_id | latency p95 | ms | 0.242 | 0.242 | 0.242 | 1 |
| program_by_id | latency p99 | ms | 0.309 | 0.309 | 0.309 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387419 | 1387419 | 1387419 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4611.823 | 4611.823 | 4611.823 | 1 |
| programs_all | cpu_ms | ms | 66650 | 66650 | 66650 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 100.117 | 100.117 | 100.117 | 1 |
| programs_all | latency p50 | ms | 62.45 | 62.45 | 62.45 | 1 |
| programs_all | latency p95 | ms | 90.304 | 90.304 | 90.304 | 1 |
| programs_all | latency p99 | ms | 95.809 | 95.809 | 95.809 | 1 |
| programs_all | logical_write_bytes | bytes | 20531866336 | 20531866336 | 20531866336 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.494 | 14.494 | 14.494 | 1 |
| programs_by_service | cpu_ms | ms | 880 | 880 | 880 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 4.995 | 4.995 | 4.995 | 1 |
| programs_by_service | latency p50 | ms | 1.016 | 1.016 | 1.016 | 1 |
| programs_by_service | latency p95 | ms | 1.236 | 1.236 | 1.236 | 1 |
| programs_by_service | latency p99 | ms | 1.37 | 1.37 | 1.37 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310806065 | 310806065 | 310806065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 958.095 | 958.095 | 958.095 | 1 |
| record_by_id | cpu_ms | ms | 150 | 150 | 150 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.921 | 0.921 | 0.921 | 1 |
| record_by_id | latency p50 | ms | 0.287 | 0.287 | 0.287 | 1 |
| record_by_id | latency p95 | ms | 0.342 | 0.342 | 0.342 | 1 |
| record_by_id | latency p99 | ms | 0.381 | 0.381 | 0.381 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474057 | 1474057 | 1474057 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3189.541 | 3189.541 | 3189.541 | 1 |
| records_list | cpu_ms | ms | 157780 | 157780 | 157780 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 167.462 | 167.462 | 167.462 | 1 |
| records_list | latency p50 | ms | 158.511 | 158.511 | 158.511 | 1 |
| records_list | latency p95 | ms | 161.621 | 161.621 | 161.621 | 1 |
| records_list | latency p99 | ms | 163.652 | 163.652 | 163.652 | 1 |
| records_list | logical_write_bytes | bytes | 12773830000 | 12773830000 | 12773830000 | 1 |
| records_list | physical_write_bytes | bytes | 30208000 | 30208000 | 30208000 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 6.3 | 6.3 | 6.3 | 1 |
| schedule_add | cpu_ms | ms | 6590 | 6590 | 6590 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 11.746 | 11.746 | 11.746 | 1 |
| schedule_add | latency p50 | ms | 7.782 | 7.782 | 7.782 | 1 |
| schedule_add | latency p95 | ms | 10.139 | 10.139 | 10.139 | 1 |
| schedule_add | latency p99 | ms | 10.791 | 10.791 | 10.791 | 1 |
| schedule_add | logical_write_bytes | bytes | 2584372975 | 2584372975 | 2584372975 | 1 |
| schedule_add | physical_write_bytes | bytes | 2584846336 | 2584846336 | 2584846336 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 125.432 | 125.432 | 125.432 | 1 |
| schedule_delete | cpu_ms | ms | 7040 | 7040 | 7040 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 11.324 | 11.324 | 11.324 | 1 |
| schedule_delete | latency p50 | ms | 7.719 | 7.719 | 7.719 | 1 |
| schedule_delete | latency p95 | ms | 10.112 | 10.112 | 10.112 | 1 |
| schedule_delete | latency p99 | ms | 10.857 | 10.857 | 10.857 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2749779466 | 2749779466 | 2749779466 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2751856640 | 2751856640 | 2751856640 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 129.266 | 129.266 | 129.266 | 1 |
| schedules_list | cpu_ms | ms | 5720 | 5720 | 5720 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 8.387 | 8.387 | 8.387 | 1 |
| schedules_list | latency p50 | ms | 6.197 | 6.197 | 6.197 | 1 |
| schedules_list | latency p95 | ms | 6.884 | 6.884 | 6.884 | 1 |
| schedules_list | latency p99 | ms | 7.266 | 7.266 | 7.266 | 1 |
| schedules_list | logical_write_bytes | bytes | 1284287000 | 1284287000 | 1284287000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 159.427 | 159.427 | 159.427 | 1 |
| startup | data_ready max | ms | 3407.268 | 3407.268 | 3407.268 | 1 |
| startup | data_ready p50 | ms | 3165.75 | 3165.75 | 3165.75 | 1 |
| startup | http_ready max | ms | 65.329 | 65.329 | 65.329 | 1 |
| startup | http_ready p50 | ms | 59.752 | 59.752 | 59.752 | 1 |
| whole_run | cgroup_peak | bytes | 433577984 | 433577984 | 433577984 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 271310 | 271310 | 271310 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 276635648 | 276635648 | 276635648 | 1 |
