---
title: "bottomField"
path: /documentation/corevideo/cvtimestampflags/bottomfield
url: https://developer.apple.com/documentation/corevideo/cvtimestampflags/bottomfield
kind: property
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# bottomField

*Type Property*

The timestamp represents the bottom lines of an interlaced image.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
static var bottomField: CVTimeStampFlags { get }
```

## See Also

### Constants

- [`hostTimeValid`](hosttimevalid.md) — The value in the host time field is valid.
- [`isInterlaced`](isinterlaced.md) — A convenience constant indicating that the timestamp is for an interlaced image.
- [`rateScalarValid`](ratescalarvalid.md) — The value in the rate scalar field is valid.
- [`smpteTimeValid`](smptetimevalid.md) — The value in the SMPTE time field is valid.
- [`topField`](topfield.md) — The timestamp represents the top lines of an interlaced image.
- [`videoHostTimeValid`](videohosttimevalid.md) — A convenience constant indicating that both the video time and host time fields are valid.
- [`videoRefreshPeriodValid`](videorefreshperiodvalid.md) — The value in the video refresh period field is valid.
- [`videoTimeValid`](videotimevalid.md) — The value in the video time field is valid.
