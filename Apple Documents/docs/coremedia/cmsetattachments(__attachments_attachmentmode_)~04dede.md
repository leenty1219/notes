---
title: "CMSetAttachments(_:attachments:attachmentMode:)"
path: /documentation/coremedia/cmsetattachments(_:attachments:attachmentmode:)
url: https://developer.apple.com/documentation/coremedia/cmsetattachments(_:attachments:attachmentmode:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSetAttachments(_:attachments:attachmentMode:)

*Function*

Sets a dictionary of attachments on an attachment bearer object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSetAttachments(_ target: CMAttachmentBearer, attachments theAttachments: CFDictionary, attachmentMode: CMAttachmentMode)
```

## Parameters

- `target`: The target `CMAttachmentBearer` to set the attachment to.
- `theAttachments`: The attachments to set, in the form of a Core Foundation dictionary.
- `attachmentMode`: Specifies the attachment mode for this attachment. A particular attachment key can only exist in a single mode at a time.

## Discussion

`CMSetAttachments` is a convenience call that in turn calls `CMSetAttachment` for each key and value in the given dictionary. All key value pairs must be in the root level of the dictionary.  Given a [`CVBuffer`](../corevideo/cvbuffer.md), `CMSetAttachments` is equivalent to `CVBufferSetAttachments`.

## See Also

### Processing Attachments

- [`CMGetAttachment(_:key:attachmentModeOut:)`](cmgetattachment(__key_attachmentmodeout_)~1bb951.md) — Returns an attachment from an attachment bearer object.
- [`CMCopyDictionaryOfAttachments(allocator:target:attachmentMode:)`](cmcopydictionaryofattachments(allocator_target_attachmentmode_)~3ca8ff.md) — Returns a dictionary of all attachments for an attachment bearer object.
- [`CMSetAttachment(_:key:value:attachmentMode:)`](cmsetattachment(__key_value_attachmentmode_)~360687.md) — Sets or adds an attachment to an attachment bearer object.
- [`CMRemoveAttachment(_:key:)`](cmremoveattachment(__key_)~d8883e.md) — Removes a specific attachment from an attachment bearer object.
- [`CMRemoveAllAttachments(_:)`](cmremoveallattachments(__)~34b545.md) — Removes all attachments from an attachment bearer object.
- [`CMPropagateAttachments(_:destination:)`](cmpropagateattachments(__destination_)~55fd2a.md) — Copies all propagable attachments from one attachment bearer object to another.
