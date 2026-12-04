---
title: "CFReadStreamGetError(_:)"
path: /documentation/corefoundation/cfreadstreamgeterror(_:)
url: https://developer.apple.com/documentation/corefoundation/cfreadstreamgeterror(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFReadStreamGetError(_:)

*Function*

Returns the error status of a stream.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFReadStreamGetError(_ stream: CFReadStream!) -> CFStreamError
```

## Parameters

- `stream`: The stream to examine.

## Return Value

The error status of `stream` returned in a [`CFStreamError`](cfstreamerror.md) structure.

## Discussion

The error field is `0` if no error has occurred. If the error field is not `0`, the `domain` field contains a code that identifies the domain in which the value of the `error` field should be interpreted.

## See Also

### Examining Stream Properties

- [`CFReadStreamCopyProperty(_:_:)`](cfreadstreamcopyproperty(____)~1bc479.md) — Returns the value of a property for a stream.
- [`CFReadStreamGetBuffer(_:_:_:)`](cfreadstreamgetbuffer(______)~e3544d.md) — Returns a pointer to a stream’s internal buffer of unread data, if possible.
- [`CFReadStreamCopyError(_:)`](cfreadstreamcopyerror(__)~c9fc1b.md) — Returns the error associated with a stream.
- [`CFReadStreamGetStatus(_:)`](cfreadstreamgetstatus(__)~8f5411.md) — Returns the current state of a stream.
- [`CFReadStreamHasBytesAvailable(_:)`](cfreadstreamhasbytesavailable(__)~fc4aef.md) — Returns a Boolean value that indicates whether a readable stream has data that can be read without blocking.
