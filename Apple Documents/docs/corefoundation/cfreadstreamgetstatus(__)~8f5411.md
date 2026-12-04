---
title: "CFReadStreamGetStatus(_:)"
path: /documentation/corefoundation/cfreadstreamgetstatus(_:)
url: https://developer.apple.com/documentation/corefoundation/cfreadstreamgetstatus(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFReadStreamGetStatus(_:)

*Function*

Returns the current state of a stream.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFReadStreamGetStatus(_ stream: CFReadStream!) -> CFStreamStatus
```

## Parameters

- `stream`: The stream to examine.

## Return Value

The current state of `stream`. See [`CFStreamStatus`](cfstreamstatus.md) for the list of possible states.

## See Also

### Examining Stream Properties

- [`CFReadStreamCopyProperty(_:_:)`](cfreadstreamcopyproperty(____)~1bc479.md) — Returns the value of a property for a stream.
- [`CFReadStreamGetBuffer(_:_:_:)`](cfreadstreamgetbuffer(______)~e3544d.md) — Returns a pointer to a stream’s internal buffer of unread data, if possible.
- [`CFReadStreamCopyError(_:)`](cfreadstreamcopyerror(__)~c9fc1b.md) — Returns the error associated with a stream.
- [`CFReadStreamGetError(_:)`](cfreadstreamgeterror(__)~f1abd4.md) — Returns the error status of a stream. *(deprecated)*
- [`CFReadStreamHasBytesAvailable(_:)`](cfreadstreamhasbytesavailable(__)~fc4aef.md) — Returns a Boolean value that indicates whether a readable stream has data that can be read without blocking.
