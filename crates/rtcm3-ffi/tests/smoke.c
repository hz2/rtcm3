/* Minimal C smoke test for the rtcm3 C FFI: links against librtcm3_ffi
 * and exercises the header end to end against real captured frames (the
 * same fixtures verified in rtcm3's own tests). */

#include <stdio.h>
#include <string.h>

#include "rtcm3.h"

static int failures = 0;

#define CHECK(cond)                                                          \
  do {                                                                       \
    if (!(cond)) {                                                           \
      fprintf(stderr, "FAIL %s:%d: %s\n", __FILE__, __LINE__, #cond);        \
      failures++;                                                            \
    }                                                                        \
  } while (0)

int main(void) {
  printf("rtcm3 version: %s\n", rtcm3_version());

  /* real captured MT1005 frame (pygpsdata-RTCM3.log via pyrtcm):
   * reference_station_id=0, ecef x/y/z ~ 4444030.8028/3085671.2349/
   * 3366658.256 meters, gps/glonass/galileo indicators all true. */
  uint8_t arp_frame[] = {
      0xd3, 0x00, 0x13, 0x3e, 0xd0, 0x00, 0x03, 0x8a, 0x58, 0xd9, 0x49,
      0x3c, 0x87, 0x2f, 0x34, 0x10, 0x9d, 0x07, 0xd6, 0xaf, 0x48, 0x20,
      0x5a, 0xd7, 0xf7};
  Rtcm3FfiError err = RTCM3_FFI_ERROR_OK;
  Rtcm3FfiMessage *arp = rtcm3_decode(arp_frame, sizeof(arp_frame), &err);
  CHECK(arp != NULL);
  CHECK(err == RTCM3_FFI_ERROR_OK);
  CHECK(rtcm3_message_type(arp) == 1005);

  Rtcm3StationArp station_arp;
  CHECK(rtcm3_message_as_station_arp(arp, &station_arp));
  CHECK(station_arp.reference_station_id == 0);
  CHECK(station_arp.gps_indicator);
  CHECK(station_arp.glonass_indicator);
  CHECK(station_arp.galileo_indicator);

  /* a non-matching accessor must fail cleanly on this handle */
  Rtcm3GlonassBias glonass_bias;
  CHECK(!rtcm3_message_as_glonass_bias(arp, &glonass_bias));

  rtcm3_message_free(arp);

  /* real captured MT1230 frame (pygpsdata-1230.bin via pyrtcm): all four
   * signal-present bits are 0, so no bias fields follow. */
  uint8_t bias_frame[] = {0xd3, 0x00, 0x04, 0x4c, 0xe0,
                           0x00, 0x80, 0xed, 0xed, 0xd6};
  Rtcm3FfiMessage *bias = rtcm3_decode(bias_frame, sizeof(bias_frame), &err);
  CHECK(bias != NULL);
  CHECK(rtcm3_message_type(bias) == 1230);

  CHECK(rtcm3_message_as_glonass_bias(bias, &glonass_bias));
  CHECK(glonass_bias.reference_station_id == 0);
  CHECK(glonass_bias.code_phase_bias_indicator);
  CHECK(!glonass_bias.l1_ca_bias_present);
  CHECK(!glonass_bias.l1_p_bias_present);
  CHECK(!glonass_bias.l2_ca_bias_present);
  CHECK(!glonass_bias.l2_p_bias_present);

  rtcm3_message_free(bias);

  /* real captured MT1077 (GPS MSM7) frame, re-framed with a freshly
   * computed CRC-24Q around the same payload verified in gps_msm7.rs's
   * own tests: 10 satellites, 2 signals, 17 cells. */
  uint8_t msm7_frame[] = {
      0xd3, 0x01, 0x0d, 0x43, 0x50, 0x00, 0x30, 0xab, 0x88, 0xa6, 0x00, 0x00,
      0x05, 0x47, 0x58, 0x02, 0x00, 0x00, 0x00, 0x00, 0x20, 0x00, 0x80, 0x00,
      0x7f, 0x7f, 0x5a, 0x5a, 0x5a, 0x8a, 0x42, 0x1a, 0x82, 0x5a, 0x92, 0x5a,
      0x38, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0d, 0x11, 0xe1, 0xa4, 0x74, 0x66,
      0x3a, 0x66, 0xe3, 0x4c, 0x2c, 0xb1, 0x7e, 0x9d, 0xf6, 0x87, 0xaf, 0xa0,
      0xee, 0xff, 0x98, 0x14, 0x28, 0x42, 0x21, 0x41, 0xfc, 0xa9, 0xfa, 0x58,
      0x96, 0x0a, 0x89, 0x4b, 0x91, 0x97, 0x31, 0x19, 0x63, 0xb6, 0x04, 0xa9,
      0xe1, 0x46, 0x39, 0x6c, 0xc3, 0x8e, 0x65, 0xd8, 0xe1, 0xaa, 0x73, 0xa5,
      0x1f, 0x3f, 0xe9, 0x79, 0x63, 0x97, 0x98, 0xc6, 0x1f, 0x60, 0x29, 0xc9,
      0xdc, 0x6b, 0xa5, 0x8e, 0xbc, 0x5a, 0x02, 0x53, 0x50, 0x82, 0x59, 0x75,
      0x06, 0x65, 0x78, 0x06, 0x59, 0x00, 0x78, 0x10, 0x4e, 0xf8, 0x54, 0x00,
      0x05, 0xb0, 0xfa, 0x83, 0x90, 0xa2, 0x83, 0x89, 0xdc, 0xfc, 0xf1, 0x6c,
      0x7c, 0xfe, 0x57, 0x7e, 0x5c, 0xdb, 0x7e, 0x68, 0x1c, 0x06, 0xc3, 0x82,
      0x07, 0x23, 0x07, 0xfa, 0xe6, 0x70, 0x7a, 0xf0, 0x03, 0xaa, 0xaa, 0xaa,
      0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa,
      0xaa, 0xa9, 0x3a, 0xaa, 0xaa, 0xaa, 0xa0, 0x00, 0x0b, 0x42, 0x60, 0xac,
      0x27, 0x09, 0xc2, 0x50, 0xb4, 0x2e, 0x0b, 0x82, 0x70, 0x88, 0x2d, 0x09,
      0x81, 0xf0, 0xb4, 0x2e, 0x0a, 0x42, 0xdf, 0x8d, 0xc1, 0x6b, 0xef, 0xf7,
      0xde, 0xb7, 0xfa, 0xf0, 0x18, 0x13, 0x27, 0xf5, 0x2f, 0xea, 0xa2, 0x4a,
      0xe4, 0x99, 0x22, 0x54, 0x04, 0xb8, 0x19, 0xec, 0xb5, 0x59, 0xde, 0x73,
      0xbc, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
      0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xa9, 0x74, 0xd0};
  Rtcm3FfiMessage *msm7 = rtcm3_decode(msm7_frame, sizeof(msm7_frame), &err);
  CHECK(msm7 != NULL);
  CHECK(err == RTCM3_FFI_ERROR_OK);
  CHECK(rtcm3_message_type(msm7) == 1077);

  Rtcm3GpsMsm7 gps_msm7;
  CHECK(rtcm3_message_as_gps_msm7(msm7, &gps_msm7));
  CHECK(gps_msm7.reference_station_id == 0);
  CHECK(gps_msm7.num_satellites == 10);
  CHECK(gps_msm7.num_signals == 2);
  CHECK(gps_msm7.num_cells == 17);
  CHECK(gps_msm7.satellites[0].rough_range_ms_raw == 75);
  CHECK(gps_msm7.satellites[0].rough_range_mod_raw == 6);
  CHECK(gps_msm7.satellites[0].rough_phase_range_rate_raw == -178);
  CHECK(gps_msm7.cells[0].fine_pseudorange_raw == 76821);
  CHECK(gps_msm7.cells[0].fine_phase_range_raw == 304801);
  CHECK(gps_msm7.cells[0].lock_time_raw == 341);
  CHECK(!gps_msm7.cells[0].half_cycle_ambiguity);
  CHECK(gps_msm7.cells[0].cnr_raw == 720);
  CHECK(gps_msm7.cells[0].fine_phase_range_rate_raw == -9231);

  rtcm3_message_free(msm7);

  /* NULL handling: decode errors must not crash, and accessors on NULL
   * must return their documented defaults rather than dereferencing
   * anything. */
  Rtcm3FfiError bad_err = RTCM3_FFI_ERROR_OK;
  uint8_t garbage[] = {0x00, 0x01, 0x02};
  CHECK(rtcm3_decode(garbage, sizeof(garbage), &bad_err) == NULL);
  CHECK(bad_err == RTCM3_FFI_ERROR_FRAME);

  CHECK(rtcm3_decode(NULL, 0, &bad_err) == NULL);
  CHECK(bad_err == RTCM3_FFI_ERROR_NULL_INPUT);

  CHECK(rtcm3_message_type(NULL) == 0xFFFF);
  CHECK(!rtcm3_message_as_station_arp(NULL, &station_arp));

  rtcm3_message_free(NULL); /* must be a safe no-op */

  if (failures == 0) {
    printf("all checks passed\n");
    return 0;
  }
  fprintf(stderr, "%d check(s) failed\n", failures);
  return 1;
}
