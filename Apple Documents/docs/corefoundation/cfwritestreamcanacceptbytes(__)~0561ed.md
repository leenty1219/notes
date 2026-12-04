---
title: "CFWriteStreamCanAcceptBytes(_:)"
path: /documentation/corefoundation/cfwritestreamcanacceptbytes(_:)
url: https://developer.apple.com/documentation/corefoundation/cfwritestreamcanacceptbytes(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFWriteStreamCanAcceptBytes(_:)

*Function*

Returns whether a writable stream can accept new data without blocking.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFWriteStreamCanAcceptBytes(_ stream: CFWriteStream!) -> Bool
```

## Parameters

- `stream`: The stream to examine.

## Return Value

`true` if data can be written to `stream` without blocking, `false` otherwise. If `stream` cannot tell if data can be written without actually trying to write the data, this function returns `true`.

## See Also

### Examining Stream Properties

- [`CFWriteStreamCopyProperty(_:_:)`](cfwritestreamcopyproperty(____)~6f234c.md) — Returns the value of a property for a stream.
- [`CFWriteStreamCopyError(_:)`](cfwritestreamcopyerror(__)~386a29.md) — Returns the error associated with a stream.
- [`CFWriteStreamGetError(_:)`](cfwritestreamgeterror(__)~baf42d.md) — Returns the error status of a stream. *(deprecated)*
- [`CFWriteStreamGetStatus(_:)`](cfwritestreamgetstatus(__)~2b45e4.md) — Returns the current state of a stream.
