---
title: "CMGetAttachment(_:key:attachmentModeOut:)"
path: /documentation/coremedia/cmgetattachment(_:key:attachmentmodeout:)
url: https://developer.apple.com/documentation/coremedia/cmgetattachment(_:key:attachmentmodeout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMGetAttachment(_:key:attachmentModeOut:)

*Function*

Returns an attachment from an attachment bearer object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMGetAttachment(_ target: CMAttachmentBearer, key: CFString, attachmentModeOut: UnsafeMutablePointer<CMAttachmentMode>?) -> CFTypeRef?
```

## Parameters

- `target`: Specifies the `CMAttachmentBearer` whose attachment you want to retrieve.
- `key`: Key in the form of a `CFString` identifying the desired attachment.
- `attachmentModeOut`: On output, `attachmentMode` points to the mode of the attachment. See [`CMAttachmentMode`](cmattachmentmode.md)for possible values. May be `NULL`.

## Return Value

The requested attachment object or `NULL` if not found.

## Discussion

You can attach any Core Foundation object to a `CMAttachmentBearer` to store additional information. `CMGetAttachment` retrieves an attachment identified by a key. Given a [`CVBuffer`](../corevideo/cvbuffer.md), `CMGetAttachment` is equivalent to [`CVBufferCopyAttachment(_:_:_:)`](../corevideo/cvbuffercopyattachment(______)~5d27b0.md).

## See Also

### Processing Attachments

- [`CMCopyDictionaryOfAttachments(allocator:target:attachmentMode:)`](cmcopydictionaryofattachments(allocator_target_attachmentmode_)~3ca8ff.md) — Returns a dictionary of all attachments for an attachment bearer object.
- [`CMSetAttachment(_:key:value:attachmentMode:)`](cmsetattachment(__key_value_attachmentmode_)~360687.md) — Sets or adds an attachment to an attachment bearer object.
- [`CMSetAttachments(_:attachments:attachmentMode:)`](cmsetattachments(__attachments_attachmentmode_)~04dede.md) — Sets a dictionary of attachments on an attachment bearer object.
- [`CMRemoveAttachment(_:key:)`](cmremoveattachment(__key_)~d8883e.md) — Removes a specific attachment from an attachment bearer object.
- [`CMRemoveAllAttachments(_:)`](cmremoveallattachments(__)~34b545.md) — Removes all attachments from an attachment bearer object.
- [`CMPropagateAttachments(_:destination:)`](cmpropagateattachments(__destination_)~55fd2a.md) — Copies all propagable attachments from one attachment bearer object to another.
