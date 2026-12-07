---
title: "CFWriteStreamGetStatus(_:)"
path: /documentation/corefoundation/cfwritestreamgetstatus(_:)
url: https://developer.apple.com/documentation/corefoundation/cfwritestreamgetstatus(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFWriteStreamGetStatus(_:)

*Function*

Returns the current state of a stream.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFWriteStreamGetStatus(_ stream: CFWriteStream!) -> CFStreamStatus
```

## Parameters

- `stream`: The stream to examine.

## Return Value

The current state of `stream`. See [`CFStreamStatus`](cfstreamstatus.md) for the list of possible states.

## See Also

### Examining Stream Properties

- [`CFWriteStreamCanAcceptBytes(_:)`](cfwritestreamcanacceptbytes(__)~0561ed.md) — Returns whether a writable stream can accept new data without blocking.
- [`CFWriteStreamCopyProperty(_:_:)`](cfwritestreamcopyproperty(____)~6f234c.md) — Returns the value of a property for a stream.
- [`CFWriteStreamCopyError(_:)`](cfwritestreamcopyerror(__)~386a29.md) — Returns the error associated with a stream.
- [`CFWriteStreamGetError(_:)`](cfwritestreamgeterror(__)~baf42d.md) — Returns the error status of a stream. *(deprecated)*
