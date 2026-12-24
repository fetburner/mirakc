# A (aarch64-small-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:28:39+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15100 | 15100 | 15100 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 163962880 | 163962880 | 163962880 | 1 |
| idle | pss | bytes | 108919808 | 108919808 | 108919808 | 1 |
| idle | rss | bytes | 110596096 | 110596096 | 110596096 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.398 | 0.398 | 0.398 | 1 |
| program_by_id | latency p50 | ms | 0.297 | 0.297 | 0.297 | 1 |
| program_by_id | latency p95 | ms | 0.327 | 0.327 | 0.327 | 1 |
| program_by_id | latency p99 | ms | 0.341 | 0.341 | 0.341 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393184 | 1393184 | 1393184 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3122.883 | 3122.883 | 3122.883 | 1 |
| programs_all | cpu_ms | ms | 58840 | 58840 | 58840 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 71.864 | 71.864 | 71.864 | 1 |
| programs_all | latency p50 | ms | 56.664 | 56.664 | 56.664 | 1 |
| programs_all | latency p95 | ms | 64.203 | 64.203 | 64.203 | 1 |
| programs_all | latency p99 | ms | 67.359 | 67.359 | 67.359 | 1 |
| programs_all | logical_write_bytes | bytes | 20531738016 | 20531738016 | 20531738016 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.535 | 17.535 | 17.535 | 1 |
| programs_by_service | cpu_ms | ms | 930 | 930 | 930 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.412 | 1.412 | 1.412 | 1 |
| programs_by_service | latency p50 | ms | 1.131 | 1.131 | 1.131 | 1 |
| programs_by_service | latency p95 | ms | 1.31 | 1.31 | 1.31 | 1 |
| programs_by_service | latency p99 | ms | 1.371 | 1.371 | 1.371 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310827684 | 310827684 | 310827684 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 857.512 | 857.512 | 857.512 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.54 | 0.54 | 0.54 | 1 |
| record_by_id | latency p50 | ms | 0.4 | 0.4 | 0.4 | 1 |
| record_by_id | latency p95 | ms | 0.45 | 0.45 | 0.45 | 1 |
| record_by_id | latency p99 | ms | 0.484 | 0.484 | 0.484 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480282 | 1480282 | 1480282 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2340.149 | 2340.149 | 2340.149 | 1 |
| records_list | cpu_ms | ms | 4900 | 4900 | 4900 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.238 | 6.238 | 6.238 | 1 |
| records_list | latency p50 | ms | 5.169 | 5.169 | 5.169 | 1 |
| records_list | latency p95 | ms | 5.611 | 5.611 | 5.611 | 1 |
| records_list | latency p99 | ms | 5.999 | 5.999 | 5.999 | 1 |
| records_list | logical_write_bytes | bytes | 129047920 | 129047920 | 129047920 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 190.713 | 190.713 | 190.713 | 1 |
| schedule_add | cpu_ms | ms | 2410 | 2410 | 2410 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.566 | 9.566 | 9.566 | 1 |
| schedule_add | latency p50 | ms | 4.982 | 4.982 | 4.982 | 1 |
| schedule_add | latency p95 | ms | 8.069 | 8.069 | 8.069 | 1 |
| schedule_add | latency p99 | ms | 8.827 | 8.827 | 8.827 | 1 |
| schedule_add | logical_write_bytes | bytes | 1005481123 | 1005481123 | 1005481123 | 1 |
| schedule_add | physical_write_bytes | bytes | 1005977600 | 1005977600 | 1005977600 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 196.795 | 196.795 | 196.795 | 1 |
| schedule_delete | cpu_ms | ms | 2430 | 2430 | 2430 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.137 | 10.137 | 10.137 | 1 |
| schedule_delete | latency p50 | ms | 4.069 | 4.069 | 4.069 | 1 |
| schedule_delete | latency p95 | ms | 8.031 | 8.031 | 8.031 | 1 |
| schedule_delete | latency p99 | ms | 8.934 | 8.934 | 8.934 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1012007028 | 1012007028 | 1012007028 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1014104064 | 1014104064 | 1014104064 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 216.554 | 216.554 | 216.554 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.513 | 0.513 | 0.513 | 1 |
| schedules_list | latency p50 | ms | 0.353 | 0.353 | 0.353 | 1 |
| schedules_list | latency p95 | ms | 0.393 | 0.393 | 0.393 | 1 |
| schedules_list | latency p99 | ms | 0.433 | 0.433 | 0.433 | 1 |
| schedules_list | logical_write_bytes | bytes | 12426000 | 12426000 | 12426000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2645.902 | 2645.902 | 2645.902 | 1 |
| startup | data_ready max | ms | 918.038 | 918.038 | 918.038 | 1 |
| startup | data_ready p50 | ms | 672.509 | 672.509 | 672.509 | 1 |
| startup | http_ready max | ms | 100.041 | 100.041 | 100.041 | 1 |
| startup | http_ready p50 | ms | 49.831 | 49.831 | 49.831 | 1 |
| whole_run | cgroup_peak | bytes | 288202752 | 288202752 | 288202752 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 280 | 280 | 280 | 1 |
| whole_run | cpu_ms | ms | 77180 | 77180 | 77180 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 229617664 | 229617664 | 229617664 | 1 |
