---
title: "CVBufferSetAttachment(_:_:_:_:)"
path: /documentation/corevideo/cvbuffersetattachment(_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvbuffersetattachment(_:_:_:_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVBufferSetAttachment(_:_:_:_:)

*Function*

Sets or adds an attachment to a Core Video buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVBufferSetAttachment(_ buffer: CVBuffer, _ key: CFString, _ value: CFTypeRef, _ attachmentMode: CVAttachmentMode)
```

## Parameters

- `buffer`: The buffer on which to add or set an attachment.
- `key`: A string that identifies the attachment, which can be of any [`CFTypeRef`](../corefoundation/cftyperef.md). See [CVBuffer Attachment Keys](cvbuffer-attachment-keys.md) and [Image Buffer Attachment Keys](image-buffer-attachment-keys.md) for predefined values.
- `value`: The attachment in the form of a Core Foundation object. If this parameter is `NULL`, the function returns an error.
- `attachmentMode`: The attachment mode for this attachment. See [`CVAttachmentMode`](cvattachmentmode.md) for possible values. Any given attachment key may exist in only one mode at a time.

## Discussion

You can attach any Core Foundation object to a Core Video buffer to store additional information.

If it doesn’t exist for the buffer object, the system adds a new attachment. If the key does exist, the system replaces the existing attachment. In both cases, the system increases the retain count of the attachment.

You can also set attachments when creating a buffer by specifying them in the [`kCVBufferPropagatedAttachmentsKey`](kcvbufferpropagatedattachmentskey.md) or [`kCVBufferNonPropagatedAttachmentsKey`](kcvbuffernonpropagatedattachmentskey.md) attributes.

To retrieve attachments, use the [`CVBufferGetAttachment(_:_:_:)`](cvbuffergetattachment(______)~cfda6c.md) or [`CVBufferGetAttachments(_:_:)`](cvbuffergetattachments(____)~d5d80d.md) functions.

## See Also

### Working with attachments

- [`CVBufferHasAttachment(_:_:)`](cvbufferhasattachment(____)~02f2f7.md) — Returns a Boolean value that indicates whether a Core Video buffer contains a specified attachment.
- [`CVBufferCopyAttachment(_:_:_:)`](cvbuffercopyattachment(______)~5d27b0.md) — Returns a copy of an attachment from a Core Video buffer.
- [`CVBufferCopyAttachments(_:_:)`](cvbuffercopyattachments(____)~ae305c.md) — Returns a copy of all attachments from a Core Video buffer.
- [`CVBufferSetAttachments(_:_:_:)`](cvbuffersetattachments(______)~7bb6fb.md) — Sets a dictionary of attachments on a Core Video buffer.
- [`CVBufferPropagateAttachments(_:_:)`](cvbufferpropagateattachments(____)~b3a27c.md) — Copies all attachments that Core Video can propagate from one buffer to another.
- [`CVBufferRemoveAttachment(_:_:)`](cvbufferremoveattachment(____)~c2178e.md) — Removes the attachment you specify from a Core Video buffer.
- [`CVBufferRemoveAllAttachments(_:)`](cvbufferremoveallattachments(__)~2ded8f.md) — Removes all attachments from a Core Video buffer.
- [`CVBufferGetAttachment(_:_:_:)`](cvbuffergetattachment(______)~cfda6c.md) — Retrieves a specific attachment of a Core Video buffer. *(deprecated)*
- [`CVBufferGetAttachments(_:_:)`](cvbuffergetattachments(____)~d5d80d.md) — Retrieves all attachments of a Core Video buffer. *(deprecated)*
