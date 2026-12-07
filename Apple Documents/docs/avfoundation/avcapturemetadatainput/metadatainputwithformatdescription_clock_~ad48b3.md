---
title: "metadataInputWithFormatDescription:clock:"
path: /documentation/avfoundation/avcapturemetadatainput/metadatainputwithformatdescription:clock:
url: https://developer.apple.com/documentation/avfoundation/avcapturemetadatainput/metadatainputwithformatdescription:clock:
kind: method
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# metadataInputWithFormatDescription:clock:

*Type Method*

Returns a metadata input instance that allows clients to provide timed metadata groups to a capture session.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 14.0+, tvOS 17.0+

```occ
+ (instancetype) metadataInputWithFormatDescription:(CMMetadataFormatDescriptionRef) desc clock:(CMClockRef) clock;
```

## Parameters

- `desc`: A [`CMFormatDescription`](../../coremedia/cmformatdescription.md) that defines the metadata to be supplied by the client. Throws [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) if `NULL` is passed.
- `clock`: A [`CMClock`](../../coremedia/cmclock.md) that provides the timebase for the supplied samples. Throws [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) if `NULL` is passed.

## See Also

### Creating metadata input

- [`init(formatDescription:clock:)`](init(formatdescription_clock_)~73a2fd.md) — Creates capture metadata input to provide timed groups to a capture session.
