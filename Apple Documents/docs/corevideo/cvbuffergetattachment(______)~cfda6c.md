---
title: "CVBufferGetAttachment(_:_:_:)"
path: /documentation/corevideo/cvbuffergetattachment(_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvbuffergetattachment(_:_:_:)
kind: func
module: Core Video
platforms: "iOS 4.0+ (deprecated 15.0), iPadOS 4.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.4+ (deprecated 12.0), tvOS 9.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 4.0+ (deprecated 8.0)"
---

# CVBufferGetAttachment(_:_:_:)

*Function*

Retrieves a specific attachment of a Core Video buffer.

**Availability:** iOS 4.0+ (deprecated 15.0), iPadOS 4.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.4+ (deprecated 12.0), tvOS 9.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 4.0+ (deprecated 8.0)

```swift
func CVBufferGetAttachment(_ buffer: CVBuffer, _ key: CFString, _ attachmentMode: UnsafeMutablePointer<CVAttachmentMode>?) -> Unmanaged<CFTypeRef>?
```

## Parameters

- `buffer`: The buffer whose attachment you want to retrieve.
- `key`: A string that identifies the attachment, which can be of any [`CFTypeRef`](../corefoundation/cftyperef.md). See [CVBuffer Attachment Keys](cvbuffer-attachment-keys.md) and [Image Buffer Attachment Keys](image-buffer-attachment-keys.md) for predefined values.
- `attachmentMode`: On output, this value points to the mode of the attachment. See [`CVAttachmentMode`](cvattachmentmode.md) for possible values. This value is [`nil`](../objectivec/nil-227m0.md) if the buffer doesn’t define an attachment mode.

## Return Value

The specified attachment, if it exists.

## See Also

### Working with attachments

- [`CVBufferHasAttachment(_:_:)`](cvbufferhasattachment(____)~02f2f7.md) — Returns a Boolean value that indicates whether a Core Video buffer contains a specified attachment.
- [`CVBufferCopyAttachment(_:_:_:)`](cvbuffercopyattachment(______)~5d27b0.md) — Returns a copy of an attachment from a Core Video buffer.
- [`CVBufferCopyAttachments(_:_:)`](cvbuffercopyattachments(____)~ae305c.md) — Returns a copy of all attachments from a Core Video buffer.
- [`CVBufferSetAttachment(_:_:_:_:)`](cvbuffersetattachment(________)~eb0ee9.md) — Sets or adds an attachment to a Core Video buffer.
- [`CVBufferSetAttachments(_:_:_:)`](cvbuffersetattachments(______)~7bb6fb.md) — Sets a dictionary of attachments on a Core Video buffer.
- [`CVBufferPropagateAttachments(_:_:)`](cvbufferpropagateattachments(____)~b3a27c.md) — Copies all attachments that Core Video can propagate from one buffer to another.
- [`CVBufferRemoveAttachment(_:_:)`](cvbufferremoveattachment(____)~c2178e.md) — Removes the attachment you specify from a Core Video buffer.
- [`CVBufferRemoveAllAttachments(_:)`](cvbufferremoveallattachments(__)~2ded8f.md) — Removes all attachments from a Core Video buffer.
- [`CVBufferGetAttachments(_:_:)`](cvbuffergetattachments(____)~d5d80d.md) — Retrieves all attachments of a Core Video buffer. *(deprecated)*
