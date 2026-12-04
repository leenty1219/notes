---
title: "kCVImageBufferTransferFunction_UseGamma"
path: /documentation/corevideo/kcvimagebuffertransferfunction_usegamma
url: https://developer.apple.com/documentation/corevideo/kcvimagebuffertransferfunction_usegamma
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCVImageBufferTransferFunction_UseGamma

*Global Variable*

A key to the transfer function that’s defined by the gamma level value of the image buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCVImageBufferTransferFunction_UseGamma: CFString
```

## Discussion

The value for the [`kCVImageBufferGammaLevelKey`](kcvimagebuffergammalevelkey.md) key defines this transfer function.

## See Also

### Constants

- [`kCVImageBufferTransferFunction_ITU_R_709_2`](kcvimagebuffertransferfunction_itu_r_709_2.md) — A key to the transfer function for high-definition and standard-definition video.
- [`kCVImageBufferTransferFunction_SMPTE_240M_1995`](kcvimagebuffertransferfunction_smpte_240m_1995.md) — A key to the transfer function for HDTV interim video.
- [`kCVImageBufferTransferFunction_sRGB`](kcvimagebuffertransferfunction_srgb.md)
- [`kCVImageBufferTransferFunction_ITU_R_2020`](kcvimagebuffertransferfunction_itu_r_2020.md)
- [`kCVImageBufferTransferFunction_SMPTE_ST_428_1`](kcvimagebuffertransferfunction_smpte_st_428_1.md)
- [`kCVImageBufferTransferFunction_ITU_R_2100_HLG`](kcvimagebuffertransferfunction_itu_r_2100_hlg.md)
- [`kCVImageBufferTransferFunction_SMPTE_ST_2084_PQ`](kcvimagebuffertransferfunction_smpte_st_2084_pq.md)
- [`kCVImageBufferLogTransferFunction_AppleLog2`](kcvimagebufferlogtransferfunction_applelog2.md)
