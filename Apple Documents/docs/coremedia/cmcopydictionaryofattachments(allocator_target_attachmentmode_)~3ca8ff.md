---
title: "CMCopyDictionaryOfAttachments(allocator:target:attachmentMode:)"
path: /documentation/coremedia/cmcopydictionaryofattachments(allocator:target:attachmentmode:)
url: https://developer.apple.com/documentation/coremedia/cmcopydictionaryofattachments(allocator:target:attachmentmode:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMCopyDictionaryOfAttachments(allocator:target:attachmentMode:)

*Function*

Returns a dictionary of all attachments for an attachment bearer object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMCopyDictionaryOfAttachments(allocator: CFAllocator?, target: CMAttachmentBearer, attachmentMode: CMAttachmentMode) -> sending CFDictionary?
```

## Parameters

- `allocator`: Allocator for the new dictionary; pass [`kCFAllocatorDefault`](../corefoundation/kcfallocatordefault.md) or `NULL` to use the default allocator.
- `target`: Specifies the [`CMAttachmentBearer`](cmattachmentbearer.md) whose attachments you want to obtain.
- `attachmentMode`: The mode of the attachments you want to obtain. See [`CMAttachmentMode`](cmattachmentmode.md) for possible values.

## Return Value

A Core Foundation dictionary with all attachments identified by their keys. If no attachment is present, the dictionary is empty. Returns `NULL` for an invalid attachment mode.

## Discussion

`CMCopyDictionaryOfAttachments` is a convenience call that returns all attachments with their corresponding keys in a new [`CFDictionary`](../corefoundation/cfdictionary.md). Given a `CVBufferRef`, `CMCopyDictionaryOfAttachments` is similar to `CVBufferGetAttachments`, except that the `CFDictionary` that `CMCopyDictionaryOfAttachments` returns isn’t updated for later changes to the attachments.

## See Also

### Processing Attachments

- [`CMGetAttachment(_:key:attachmentModeOut:)`](cmgetattachment(__key_attachmentmodeout_)~1bb951.md) — Returns an attachment from an attachment bearer object.
- [`CMSetAttachment(_:key:value:attachmentMode:)`](cmsetattachment(__key_value_attachmentmode_)~360687.md) — Sets or adds an attachment to an attachment bearer object.
- [`CMSetAttachments(_:attachments:attachmentMode:)`](cmsetattachments(__attachments_attachmentmode_)~04dede.md) — Sets a dictionary of attachments on an attachment bearer object.
- [`CMRemoveAttachment(_:key:)`](cmremoveattachment(__key_)~d8883e.md) — Removes a specific attachment from an attachment bearer object.
- [`CMRemoveAllAttachments(_:)`](cmremoveallattachments(__)~34b545.md) — Removes all attachments from an attachment bearer object.
- [`CMPropagateAttachments(_:destination:)`](cmpropagateattachments(__destination_)~55fd2a.md) — Copies all propagable attachments from one attachment bearer object to another.
