---
title: "CMRemoveAttachment(_:key:)"
path: /documentation/coremedia/cmremoveattachment(_:key:)
url: https://developer.apple.com/documentation/coremedia/cmremoveattachment(_:key:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMRemoveAttachment(_:key:)

*Function*

Removes a specific attachment from an attachment bearer object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMRemoveAttachment(_ target: CMAttachmentBearer, key: CFString)
```

## Parameters

- `target`: The `CMAttachmentBearer` containing the attachment to remove.
- `key`: Key in the form of a Core Foundation string identifying the desired attachment.

## Discussion

If the attachment exists, the function removes the attachment and decrements the retain count. Given a [`CVBuffer`](../corevideo/cvbuffer.md), `CMRemoveAttachment` is equivalent to `CVBufferRemoveAttachment`.

## See Also

### Processing Attachments

- [`CMGetAttachment(_:key:attachmentModeOut:)`](cmgetattachment(__key_attachmentmodeout_)~1bb951.md) — Returns an attachment from an attachment bearer object.
- [`CMCopyDictionaryOfAttachments(allocator:target:attachmentMode:)`](cmcopydictionaryofattachments(allocator_target_attachmentmode_)~3ca8ff.md) — Returns a dictionary of all attachments for an attachment bearer object.
- [`CMSetAttachment(_:key:value:attachmentMode:)`](cmsetattachment(__key_value_attachmentmode_)~360687.md) — Sets or adds an attachment to an attachment bearer object.
- [`CMSetAttachments(_:attachments:attachmentMode:)`](cmsetattachments(__attachments_attachmentmode_)~04dede.md) — Sets a dictionary of attachments on an attachment bearer object.
- [`CMRemoveAllAttachments(_:)`](cmremoveallattachments(__)~34b545.md) — Removes all attachments from an attachment bearer object.
- [`CMPropagateAttachments(_:destination:)`](cmpropagateattachments(__destination_)~55fd2a.md) — Copies all propagable attachments from one attachment bearer object to another.
