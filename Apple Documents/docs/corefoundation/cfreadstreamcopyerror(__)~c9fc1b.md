---
title: "CFReadStreamCopyError(_:)"
path: /documentation/corefoundation/cfreadstreamcopyerror(_:)
url: https://developer.apple.com/documentation/corefoundation/cfreadstreamcopyerror(_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFReadStreamCopyError(_:)

*Function*

Returns the error associated with a stream.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFReadStreamCopyError(_ stream: CFReadStream!) -> CFError!
```

## Parameters

- `stream`: The stream to examine.

## Return Value

A CFError object that describes the current problem with stream, or `NULL` if there is no error. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Examining Stream Properties

- [`CFReadStreamCopyProperty(_:_:)`](cfreadstreamcopyproperty(____)~1bc479.md) — Returns the value of a property for a stream.
- [`CFReadStreamGetBuffer(_:_:_:)`](cfreadstreamgetbuffer(______)~e3544d.md) — Returns a pointer to a stream’s internal buffer of unread data, if possible.
- [`CFReadStreamGetError(_:)`](cfreadstreamgeterror(__)~f1abd4.md) — Returns the error status of a stream. *(deprecated)*
- [`CFReadStreamGetStatus(_:)`](cfreadstreamgetstatus(__)~8f5411.md) — Returns the current state of a stream.
- [`CFReadStreamHasBytesAvailable(_:)`](cfreadstreamhasbytesavailable(__)~fc4aef.md) — Returns a Boolean value that indicates whether a readable stream has data that can be read without blocking.
