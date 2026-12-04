---
title: "CMSampleBufferCopySampleBufferForRange(allocator:sampleBuffer:sampleRange:sampleBufferOut:)"
path: /documentation/coremedia/cmsamplebuffercopysamplebufferforrange(allocator:samplebuffer:samplerange:samplebufferout:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffercopysamplebufferforrange(allocator:samplebuffer:samplerange:samplebufferout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferCopySampleBufferForRange(allocator:sampleBuffer:sampleRange:sampleBufferOut:)

*Function*

Creates a sample buffer that contains a range of samples from an existing sample buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferCopySampleBufferForRange(allocator: CFAllocator?, sampleBuffer sbuf: CMSampleBuffer, sampleRange: CFRange, sampleBufferOut: UnsafeMutablePointer<CMSampleBuffer?>) -> OSStatus
```

## Parameters

- `allocator`: The allocator to use for allocating the `CMSampleBuffer` object. Pass `kCFAllocatorDefault` to use the default allocator.
- `sbuf`: The sample buffer containing the original samples.
- `sampleRange`: The range of samples to copy from `sbuf`, where sample 0 is the first sample in the `sbuf`.``
- `sampleBufferOut`: On output, points to the newly created `CMSampleBuffer`.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

> **Note**
>
>  Samples containing non-interleaved audio aren’t supported.

## See Also

### Copying Sample Buffers

- [`CMSampleBufferCreateCopy(allocator:sampleBuffer:sampleBufferOut:)`](cmsamplebuffercreatecopy(allocator_samplebuffer_samplebufferout_)~c07d5e.md) — Creates a copy of a sample buffer.
- [`CMSampleBufferCreateCopyWithNewTiming(allocator:sampleBuffer:sampleTimingEntryCount:sampleTimingArray:sampleBufferOut:)`](cmsamplebuffercreatecopywithnewtiming(allocator_samplebuffer_sampletimingentrycount_sampletimingarray_samplebufferout_)~9691fd.md) — Creates a copy of a sample buffer with new timing information.
