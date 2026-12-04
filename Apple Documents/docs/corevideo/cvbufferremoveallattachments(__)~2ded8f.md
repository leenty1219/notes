---
title: "CVBufferRemoveAllAttachments(_:)"
path: /documentation/corevideo/cvbufferremoveallattachments(_:)
url: https://developer.apple.com/documentation/corevideo/cvbufferremoveallattachments(_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVBufferRemoveAllAttachments(_:)

*Function*

Removes all attachments from a Core Video buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVBufferRemoveAllAttachments(_ buffer: CVBuffer)
```

## Parameters

- `buffer`: The buffer whose attachments you want to remove.

## Discussion

This function removes all attachments from a buffer and decrements their reference counts.

## See Also

### Working with attachments

- [`CVBufferHasAttachment(_:_:)`](cvbufferhasattachment(____)~02f2f7.md) — Returns a Boolean value that indicates whether a Core Video buffer contains a specified attachment.
- [`CVBufferCopyAttachment(_:_:_:)`](cvbuffercopyattachment(______)~5d27b0.md) — Returns a copy of an attachment from a Core Video buffer.
- [`CVBufferCopyAttachments(_:_:)`](cvbuffercopyattachments(____)~ae305c.md) — Returns a copy of all attachments from a Core Video buffer.
- [`CVBufferSetAttachment(_:_:_:_:)`](cvbuffersetattachment(________)~eb0ee9.md) — Sets or adds an attachment to a Core Video buffer.
- [`CVBufferSetAttachments(_:_:_:)`](cvbuffersetattachments(______)~7bb6fb.md) — Sets a dictionary of attachments on a Core Video buffer.
- [`CVBufferPropagateAttachments(_:_:)`](cvbufferpropagateattachments(____)~b3a27c.md) — Copies all attachments that Core Video can propagate from one buffer to another.
- [`CVBufferRemoveAttachment(_:_:)`](cvbufferremoveattachment(____)~c2178e.md) — Removes the attachment you specify from a Core Video buffer.
- [`CVBufferGetAttachment(_:_:_:)`](cvbuffergetattachment(______)~cfda6c.md) — Retrieves a specific attachment of a Core Video buffer. *(deprecated)*
- [`CVBufferGetAttachments(_:_:)`](cvbuffergetattachments(____)~d5d80d.md) — Retrieves all attachments of a Core Video buffer. *(deprecated)*
