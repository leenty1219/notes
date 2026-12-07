---
title: "CMRemoveAllAttachments(_:)"
path: /documentation/coremedia/cmremoveallattachments(_:)
url: https://developer.apple.com/documentation/coremedia/cmremoveallattachments(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMRemoveAllAttachments(_:)

*Function*

Removes all attachments from an attachment bearer object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMRemoveAllAttachments(_ target: CMAttachmentBearer)
```

## Parameters

- `target`: The `CMAttachmentBearer` whose attachment you want to remove.

## Discussion

While `CMRemoveAttachment` removes a specific attachment identified by a key, `CMRemoveAllAttachments` removes all attachments of a `CMAttachmentBearer` and decrements their retain counts.  Given a [`CVBuffer`](../corevideo/cvbuffer.md), `CMRemoveAllAttachments` is equivalent to `CVBufferRemoveAllAttachments`.

## See Also

### Processing Attachments

- [`CMGetAttachment(_:key:attachmentModeOut:)`](cmgetattachment(__key_attachmentmodeout_)~1bb951.md) — Returns an attachment from an attachment bearer object.
- [`CMCopyDictionaryOfAttachments(allocator:target:attachmentMode:)`](cmcopydictionaryofattachments(allocator_target_attachmentmode_)~3ca8ff.md) — Returns a dictionary of all attachments for an attachment bearer object.
- [`CMSetAttachment(_:key:value:attachmentMode:)`](cmsetattachment(__key_value_attachmentmode_)~360687.md) — Sets or adds an attachment to an attachment bearer object.
- [`CMSetAttachments(_:attachments:attachmentMode:)`](cmsetattachments(__attachments_attachmentmode_)~04dede.md) — Sets a dictionary of attachments on an attachment bearer object.
- [`CMRemoveAttachment(_:key:)`](cmremoveattachment(__key_)~d8883e.md) — Removes a specific attachment from an attachment bearer object.
- [`CMPropagateAttachments(_:destination:)`](cmpropagateattachments(__destination_)~55fd2a.md) — Copies all propagable attachments from one attachment bearer object to another.
