---
title: "CVBuffer Attribute Keys"
path: /documentation/corevideo/cvbuffer-attribute-keys
url: https://developer.apple.com/documentation/corevideo/cvbuffer-attribute-keys
kind: collectionGroup
module: Core Video
---

# CVBuffer Attribute Keys

*API Collection*

The attributes associated with Core Video buffers.

## Overview

These attributes let you set multiple attachments at the time of buffer creation, rather than having to call [`CVBufferSetAttachment(_:_:_:_:)`](cvbuffersetattachment(________)~eb0ee9.md) for each attachment.

## Topics

### Constants

- [`kCVBufferPropagatedAttachmentsKey`](kcvbufferpropagatedattachmentskey.md) — Attachments that should be copied when using the [`CVBufferPropagateAttachments(_:_:)`](cvbufferpropagateattachments(____)~b3a27c.md) function (type `CFDictionary`, containing a list of attachments as key-value pairs).
- [`kCVBufferNonPropagatedAttachmentsKey`](kcvbuffernonpropagatedattachmentskey.md) — Attachments that should not be copied when using the [`CVBufferPropagateAttachments(_:_:)`](cvbufferpropagateattachments(____)~b3a27c.md) function (type `CFDictionary`, containing a list of attachments as key-value pairs).

## See Also

### Constants

- [CVBuffer Attachment Keys](cvbuffer-attachment-keys.md) — The attachment types for a Core Video buffer.
