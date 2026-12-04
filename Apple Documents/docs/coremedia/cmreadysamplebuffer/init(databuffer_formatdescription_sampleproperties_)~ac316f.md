---
title: "init(dataBuffer:formatDescription:sampleProperties:)"
path: /documentation/coremedia/cmreadysamplebuffer/init(databuffer:formatdescription:sampleproperties:)
url: https://developer.apple.com/documentation/coremedia/cmreadysamplebuffer/init(databuffer:formatdescription:sampleproperties:)
kind: init
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(dataBuffer:formatDescription:sampleProperties:)

*Initializer*

Creates a sample buffer with media data.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(dataBuffer content: Content, formatDescription: CMFormatDescription, sampleProperties: CMSampleBuffer.SamplePropertiesCollection)
```

## Parameters

- `formatDescription`: Format description of the content.
- `sampleProperties`: Properties of samples in the sample buffer.
