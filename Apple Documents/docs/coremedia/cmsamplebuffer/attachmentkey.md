---
title: "CMSampleBuffer.AttachmentKey"
path: /documentation/coremedia/cmsamplebuffer/attachmentkey
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/attachmentkey
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBuffer.AttachmentKey

*Structure*

Keys that identify sample buffer attachments.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct AttachmentKey
```

## Topics

### Attachment Keys

- [`cameraIntrinsicMatrix`](attachmentkey/cameraintrinsicmatrix.md)
- [`displayEmptyMediaImmediately`](attachmentkey/displayemptymediaimmediately.md)
- [`drainAfterDecoding`](attachmentkey/drainafterdecoding.md)
- [`droppedFrameReason`](attachmentkey/droppedframereason.md)
- [`droppedFrameReasonInfo`](attachmentkey/droppedframereasoninfo.md)
- [`emptyMedia`](attachmentkey/emptymedia.md)
- [`endsPreviousSampleDuration`](attachmentkey/endsprevioussampleduration.md)
- [`fillDiscontinuitiesWithSilence`](attachmentkey/filldiscontinuitieswithsilence.md)
- [`forceKeyFrame`](attachmentkey/forcekeyframe.md)
- [`gradualDecoderRefresh`](attachmentkey/gradualdecoderrefresh.md)
- [`permanentEmptyMedia`](attachmentkey/permanentemptymedia.md)
- [`postNotificationWhenConsumed`](attachmentkey/postnotificationwhenconsumed.md)
- [`resetDecoderBeforeDecoding`](attachmentkey/resetdecoderbeforedecoding.md)
- [`resumeOutput`](attachmentkey/resumeoutput.md)
- [`reverse`](attachmentkey/reverse.md)
- [`sampleReferenceByteOffset`](attachmentkey/samplereferencebyteoffset.md)
- [`sampleReferenceURL`](attachmentkey/samplereferenceurl.md)
- [`speedMultiplier`](attachmentkey/speedmultiplier.md)
- [`stillImageLensStabilizationInfo`](attachmentkey/stillimagelensstabilizationinfo.md)
- [`transitionID`](attachmentkey/transitionid.md)
- [`trimDurationAtEnd`](attachmentkey/trimdurationatend.md)
- [`trimDurationAtStart`](attachmentkey/trimdurationatstart.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing Attachments

- [`sampleAttachments`](sampleattachments-swift.property.md) — An array of sample attachments.
- [`CMSampleBuffer.SampleAttachmentsArray`](sampleattachmentsarray.md)
- [`CMSampleBuffer.PerSampleAttachmentsDictionary`](persampleattachmentsdictionary.md) — A structure that defines keys to identify per-sample attachments.
