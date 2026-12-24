# B-delete (aarch64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:45:01+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2981888 | 2981888 | 2981888 | 1 |
| idle | cgroup_current | bytes | 164982784 | 164982784 | 164982784 | 1 |
| idle | pss | bytes | 110600192 | 110600192 | 110600192 | 1 |
| idle | rss | bytes | 112324608 | 112324608 | 112324608 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.211 | 0.211 | 0.211 | 1 |
| program_by_id | latency p50 | ms | 0.078 | 0.078 | 0.078 | 1 |
| program_by_id | latency p95 | ms | 0.085 | 0.085 | 0.085 | 1 |
| program_by_id | latency p99 | ms | 0.097 | 0.097 | 0.097 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388583 | 1388583 | 1388583 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11859.634 | 11859.634 | 11859.634 | 1 |
| programs_all | cpu_ms | ms | 44910 | 44910 | 44910 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 72.73 | 72.73 | 72.73 | 1 |
| programs_all | latency p50 | ms | 42.963 | 42.963 | 42.963 | 1 |
| programs_all | latency p95 | ms | 54.577 | 54.577 | 54.577 | 1 |
| programs_all | latency p99 | ms | 56.804 | 56.804 | 56.804 | 1 |
| programs_all | logical_write_bytes | bytes | 20531658080 | 20531658080 | 20531658080 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 22.641 | 22.641 | 22.641 | 1 |
| programs_by_service | cpu_ms | ms | 580 | 580 | 580 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.19 | 1.19 | 1.19 | 1 |
| programs_by_service | latency p50 | ms | 0.58 | 0.58 | 0.58 | 1 |
| programs_by_service | latency p95 | ms | 0.949 | 0.949 | 0.949 | 1 |
| programs_by_service | latency p99 | ms | 1.088 | 1.088 | 1.088 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310918850 | 310918850 | 310918850 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1584.441 | 1584.441 | 1584.441 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.28 | 0.28 | 0.28 | 1 |
| record_by_id | latency p50 | ms | 0.126 | 0.126 | 0.126 | 1 |
| record_by_id | latency p95 | ms | 0.136 | 0.136 | 0.136 | 1 |
| record_by_id | latency p99 | ms | 0.18 | 0.18 | 0.18 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482445 | 1482445 | 1482445 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 7589.061 | 7589.061 | 7589.061 | 1 |
| records_list | cpu_ms | ms | 830 | 830 | 830 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.183 | 1.183 | 1.183 | 1 |
| records_list | latency p50 | ms | 0.898 | 0.898 | 0.898 | 1 |
| records_list | latency p95 | ms | 0.943 | 0.943 | 0.943 | 1 |
| records_list | latency p99 | ms | 0.999 | 0.999 | 0.999 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1105.451 | 1105.451 | 1105.451 | 1 |
| schedule_add | cpu_ms | ms | 320 | 320 | 320 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.721 | 5.721 | 5.721 | 1 |
| schedule_add | latency p50 | ms | 1.056 | 1.056 | 1.056 | 1 |
| schedule_add | latency p95 | ms | 1.196 | 1.196 | 1.196 | 1 |
| schedule_add | latency p99 | ms | 2.147 | 2.147 | 2.147 | 1 |
| schedule_add | logical_write_bytes | bytes | 76816684 | 76816684 | 76816684 | 1 |
| schedule_add | physical_write_bytes | bytes | 82833408 | 82833408 | 82833408 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 907.511 | 907.511 | 907.511 | 1 |
| schedule_delete | cpu_ms | ms | 280 | 280 | 280 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.848 | 5.848 | 5.848 | 1 |
| schedule_delete | latency p50 | ms | 0.959 | 0.959 | 0.959 | 1 |
| schedule_delete | latency p95 | ms | 1.098 | 1.098 | 1.098 | 1 |
| schedule_delete | latency p99 | ms | 1.793 | 1.793 | 1.793 | 1 |
| schedule_delete | logical_write_bytes | bytes | 71183260 | 71183260 | 71183260 | 1 |
| schedule_delete | physical_write_bytes | bytes | 79368192 | 79368192 | 79368192 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 991.586 | 991.586 | 991.586 | 1 |
| schedules_list | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.337 | 0.337 | 0.337 | 1 |
| schedules_list | latency p50 | ms | 0.098 | 0.098 | 0.098 | 1 |
| schedules_list | latency p95 | ms | 0.107 | 0.107 | 0.107 | 1 |
| schedules_list | latency p99 | ms | 0.192 | 0.192 | 0.192 | 1 |
| schedules_list | logical_write_bytes | bytes | 12291000 | 12291000 | 12291000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9501.608 | 9501.608 | 9501.608 | 1 |
| startup | data_ready max | ms | 365.157 | 365.157 | 365.157 | 1 |
| startup | data_ready p50 | ms | 359.731 | 359.731 | 359.731 | 1 |
| startup | http_ready max | ms | 49.397 | 49.397 | 49.397 | 1 |
| startup | http_ready p50 | ms | 45.997 | 45.997 | 45.997 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 150 | 150 | 150 | 1 |
| whole_run | cpu_ms | ms | 52080 | 52080 | 52080 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 235429888 | 235429888 | 235429888 | 1 |
