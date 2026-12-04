---
title: "CMSampleBufferGetFormatDescription(_:)"
path: /documentation/coremedia/cmsamplebuffergetformatdescription(_:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffergetformatdescription(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferGetFormatDescription(_:)

*Function*

Returns the format description of the samples in a sample buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferGetFormatDescription(_ sbuf: CMSampleBuffer) -> CMFormatDescription?
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being interrogated.

## Return Value

The format description of the samples in the `CMSampleBuffer` or `NULL` if there is an error.

## Discussion

On return, the caller doesn’t own the returned `formatDesc`, and must retain it explicitly if the caller needs to maintain a reference to it.
