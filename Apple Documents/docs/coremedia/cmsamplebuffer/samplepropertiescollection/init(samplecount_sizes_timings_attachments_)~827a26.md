---
title: "init(sampleCount:sizes:timings:attachments:)"
path: /documentation/coremedia/cmsamplebuffer/samplepropertiescollection/init(samplecount:sizes:timings:attachments:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/samplepropertiescollection/init(samplecount:sizes:timings:attachments:)
kind: init
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(sampleCount:sizes:timings:attachments:)

*Initializer*

Create a collection with specified sample information.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(sampleCount: Int, sizes: CMSampleBuffer.SizePerSample?, timings: CMSampleBuffer.TimingPerSample?, attachments: [CMSampleBuffer.SampleAttachments]? = nil)
```

## Parameters

- `sampleCount`: Number of samples. Must be greater than 0.
- `sizes`: Size information of each sample.
- `timings`: Timing information of each sample.
- `attachments`: Attachments for each sample.
