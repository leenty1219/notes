---
title: "CFReadStreamHasBytesAvailable(_:)"
path: /documentation/corefoundation/cfreadstreamhasbytesavailable(_:)
url: https://developer.apple.com/documentation/corefoundation/cfreadstreamhasbytesavailable(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFReadStreamHasBytesAvailable(_:)

*Function*

Returns a Boolean value that indicates whether a readable stream has data that can be read without blocking.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFReadStreamHasBytesAvailable(_ stream: CFReadStream!) -> Bool
```

## Parameters

- `stream`: The stream to examine.

## Return Value

`TRUE` if data can be read from `stream` without blocking, otherwise `FALSE`. If `stream` cannot tell if data is available without actually trying to read the data, this function returns `TRUE`.

## See Also

### Examining Stream Properties

- [`CFReadStreamCopyProperty(_:_:)`](cfreadstreamcopyproperty(____)~1bc479.md) — Returns the value of a property for a stream.
- [`CFReadStreamGetBuffer(_:_:_:)`](cfreadstreamgetbuffer(______)~e3544d.md) — Returns a pointer to a stream’s internal buffer of unread data, if possible.
- [`CFReadStreamCopyError(_:)`](cfreadstreamcopyerror(__)~c9fc1b.md) — Returns the error associated with a stream.
- [`CFReadStreamGetError(_:)`](cfreadstreamgeterror(__)~f1abd4.md) — Returns the error status of a stream. *(deprecated)*
- [`CFReadStreamGetStatus(_:)`](cfreadstreamgetstatus(__)~8f5411.md) — Returns the current state of a stream.
