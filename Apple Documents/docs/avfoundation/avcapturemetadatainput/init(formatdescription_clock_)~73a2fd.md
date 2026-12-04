---
title: "init(formatDescription:clock:)"
path: /documentation/avfoundation/avcapturemetadatainput/init(formatdescription:clock:)
url: https://developer.apple.com/documentation/avfoundation/avcapturemetadatainput/init(formatdescription:clock:)
kind: init
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# init(formatDescription:clock:)

*Initializer*

Creates capture metadata input to provide timed groups to a capture session.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
init(formatDescription desc: CMMetadataFormatDescription, clock: CMClock)
```

## Parameters

- `desc`: A [`CMFormatDescription`](../../coremedia/cmformatdescription.md) that defines the metadata to be supplied by the client. Throws [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) if `NULL` is passed.
- `clock`: A [`CMClock`](../../coremedia/cmclock.md) that provides the timebase for the supplied samples. Throws [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) if `NULL` is passed.
