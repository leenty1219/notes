---
title: "CFWriteStreamGetError(_:)"
path: /documentation/corefoundation/cfwritestreamgeterror(_:)
url: https://developer.apple.com/documentation/corefoundation/cfwritestreamgeterror(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFWriteStreamGetError(_:)

*Function*

Returns the error status of a stream.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFWriteStreamGetError(_ stream: CFWriteStream!) -> CFStreamError
```

## Parameters

- `stream`: The stream to examine.

## Return Value

The error status of `stream` returned in a CFStreamError structure.

## See Also

### Examining Stream Properties

- [`CFWriteStreamCanAcceptBytes(_:)`](cfwritestreamcanacceptbytes(__)~0561ed.md) — Returns whether a writable stream can accept new data without blocking.
- [`CFWriteStreamCopyProperty(_:_:)`](cfwritestreamcopyproperty(____)~6f234c.md) — Returns the value of a property for a stream.
- [`CFWriteStreamCopyError(_:)`](cfwritestreamcopyerror(__)~386a29.md) — Returns the error associated with a stream.
- [`CFWriteStreamGetStatus(_:)`](cfwritestreamgetstatus(__)~2b45e4.md) — Returns the current state of a stream.
