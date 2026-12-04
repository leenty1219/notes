---
title: "CFStringInlineBuffer"
path: /documentation/corefoundation/cfstringinlinebuffer
url: https://developer.apple.com/documentation/corefoundation/cfstringinlinebuffer
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringInlineBuffer

*Structure*

Defines the buffer and related fields used for in-line buffer access of characters in CFString objects.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFStringInlineBuffer
```

## Overview

This structure is used for in-line buffer access of characters contained by a CFString object. Use the [`CFStringInitInlineBuffer(_:_:_:)`](cfstringinitinlinebuffer(______)~86542d.md) function for initializing the fields of this structure; do not do it manually. Once the buffer is initialized, use the [`CFStringGetCharacterFromInlineBuffer(_:_:)`](cfstringgetcharacterfrominlinebuffer(____)~77aeb8.md) function to access characters from the buffer. Do not access the fields directly as they might change between releases.

The only reason this structure is not opaque is to allow the in-line functions to access its fields.

## Topics

### Initializers

- [`init()`](cfstringinlinebuffer/init().md)
- [`init(buffer:theString:directUniCharBuffer:directCStringBuffer:rangeToBuffer:bufferedRangeStart:bufferedRangeEnd:)`](cfstringinlinebuffer/init(buffer_thestring_directunicharbuffer_directcstringbuffer_rangetobuffer_bufferedrangestart_bufferedrangeend_)~615a2a.md)

### Instance Properties

- [`buffer`](cfstringinlinebuffer/buffer.md)
- [`bufferedRangeEnd`](cfstringinlinebuffer/bufferedrangeend.md)
- [`bufferedRangeStart`](cfstringinlinebuffer/bufferedrangestart.md)
- [`directCStringBuffer`](cfstringinlinebuffer/directcstringbuffer.md)
- [`directUniCharBuffer`](cfstringinlinebuffer/directunicharbuffer.md)
- [`rangeToBuffer`](cfstringinlinebuffer/rangetobuffer.md)
- [`theString`](cfstringinlinebuffer/thestring.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Data Types

- [`CFStringEncoding`](cfstringencoding.md) — An integer type for constants used to specify supported string encodings in various CFString functions.
- [`CFStringEncodings`](cfstringencodings.md) — Index type for constants used to specify external string encodings.
- [`CFStringCompareFlags`](cfstringcompareflags.md) — A [`CFOptionFlags`](cfoptionflags.md) type for specifying options for string comparison .
