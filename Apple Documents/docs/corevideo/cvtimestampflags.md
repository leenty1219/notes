---
title: "CVTimeStampFlags"
path: /documentation/corevideo/cvtimestampflags
url: https://developer.apple.com/documentation/corevideo/cvtimestampflags
kind: struct
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVTimeStampFlags

*Structure*

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct CVTimeStampFlags
```

## Topics

### Constants

- [`bottomField`](cvtimestampflags/bottomfield.md) — The timestamp represents the bottom lines of an interlaced image.
- [`hostTimeValid`](cvtimestampflags/hosttimevalid.md) — The value in the host time field is valid.
- [`isInterlaced`](cvtimestampflags/isinterlaced.md) — A convenience constant indicating that the timestamp is for an interlaced image.
- [`rateScalarValid`](cvtimestampflags/ratescalarvalid.md) — The value in the rate scalar field is valid.
- [`smpteTimeValid`](cvtimestampflags/smptetimevalid.md) — The value in the SMPTE time field is valid.
- [`topField`](cvtimestampflags/topfield.md) — The timestamp represents the top lines of an interlaced image.
- [`videoHostTimeValid`](cvtimestampflags/videohosttimevalid.md) — A convenience constant indicating that both the video time and host time fields are valid.
- [`videoRefreshPeriodValid`](cvtimestampflags/videorefreshperiodvalid.md) — The value in the video refresh period field is valid.
- [`videoTimeValid`](cvtimestampflags/videotimevalid.md) — The value in the video time field is valid.

### Initializers

- [`init(rawValue:)`](cvtimestampflags/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Enumerations

- [`CVSMPTETimeType`](cvsmptetimetype.md)
- [`CVSMPTETimeFlags`](cvsmptetimeflags.md)
- [`CVTimeFlags`](cvtimeflags.md)
