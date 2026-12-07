---
title: "init(sampleDataReference:formatDescription:sampleProperties:)"
path: /documentation/coremedia/cmreadysamplebuffer/init(sampledatareference:formatdescription:sampleproperties:)
url: https://developer.apple.com/documentation/coremedia/cmreadysamplebuffer/init(sampledatareference:formatdescription:sampleproperties:)
kind: init
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(sampleDataReference:formatDescription:sampleProperties:)

*Initializer*

Creates a sample buffer with references to sample data.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(sampleDataReference content: Content, formatDescription: CMFormatDescription, sampleProperties: CMSampleBuffer.SamplePropertiesCollection)
```

## Parameters

- `formatDescription`: Format description of the content.
- `sampleProperties`: Properties of samples in the sample buffer.
