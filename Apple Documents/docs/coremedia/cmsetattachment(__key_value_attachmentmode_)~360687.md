---
title: "CMSetAttachment(_:key:value:attachmentMode:)"
path: /documentation/coremedia/cmsetattachment(_:key:value:attachmentmode:)
url: https://developer.apple.com/documentation/coremedia/cmsetattachment(_:key:value:attachmentmode:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSetAttachment(_:key:value:attachmentMode:)

*Function*

Sets or adds an attachment to an attachment bearer object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSetAttachment(_ target: CMAttachmentBearer, key: CFString, value: CFTypeRef?, attachmentMode: CMAttachmentMode)
```

## Parameters

- `target`: The `CMAttachmentBearer` object on which to add or set attachments.
- `key`: A `CFString` key identifying the desired attachment.
- `value`: A Core Foundation object attachment. If this parameter is `NULL`, the function returns an error.
- `attachmentMode`: Specifies the attachment mode for this attachment. Any given attachment key may exist in only one mode at a time.

## Discussion

You can attach any Core Foundation object to a `CMAttachmentBearer` object to store additional information. `CMSetAttachment` stores an attachment identified by a key. If the key doesn’t currently exist for the `CMAttachmentBearer` object when you call this function, the function adds the new attachment. If the key does exist, the function replaces the existing attachment. In both cases the function increments the retain count of the attachment. The value can be any `CFType` but a `NULL` value results in an error. Given a [`CVBuffer`](../corevideo/cvbuffer.md), `CMSetAttachment` is equivalent to `CVBufferSetAttachment`.

## See Also

### Processing Attachments

- [`CMGetAttachment(_:key:attachmentModeOut:)`](cmgetattachment(__key_attachmentmodeout_)~1bb951.md) — Returns an attachment from an attachment bearer object.
- [`CMCopyDictionaryOfAttachments(allocator:target:attachmentMode:)`](cmcopydictionaryofattachments(allocator_target_attachmentmode_)~3ca8ff.md) — Returns a dictionary of all attachments for an attachment bearer object.
- [`CMSetAttachments(_:attachments:attachmentMode:)`](cmsetattachments(__attachments_attachmentmode_)~04dede.md) — Sets a dictionary of attachments on an attachment bearer object.
- [`CMRemoveAttachment(_:key:)`](cmremoveattachment(__key_)~d8883e.md) — Removes a specific attachment from an attachment bearer object.
- [`CMRemoveAllAttachments(_:)`](cmremoveallattachments(__)~34b545.md) — Removes all attachments from an attachment bearer object.
- [`CMPropagateAttachments(_:destination:)`](cmpropagateattachments(__destination_)~55fd2a.md) — Copies all propagable attachments from one attachment bearer object to another.
