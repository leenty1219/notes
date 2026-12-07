---
title: "CFWriteStreamCopyError(_:)"
path: /documentation/corefoundation/cfwritestreamcopyerror(_:)
url: https://developer.apple.com/documentation/corefoundation/cfwritestreamcopyerror(_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFWriteStreamCopyError(_:)

*Function*

Returns the error associated with a stream.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFWriteStreamCopyError(_ stream: CFWriteStream!) -> CFError!
```

## Parameters

- `stream`: The stream to examine.

## Return Value

A CFError object that describes the current problem with stream, or `NULL` if there is no error. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Examining Stream Properties

- [`CFWriteStreamCanAcceptBytes(_:)`](cfwritestreamcanacceptbytes(__)~0561ed.md) — Returns whether a writable stream can accept new data without blocking.
- [`CFWriteStreamCopyProperty(_:_:)`](cfwritestreamcopyproperty(____)~6f234c.md) — Returns the value of a property for a stream.
- [`CFWriteStreamGetError(_:)`](cfwritestreamgeterror(__)~baf42d.md) — Returns the error status of a stream. *(deprecated)*
- [`CFWriteStreamGetStatus(_:)`](cfwritestreamgetstatus(__)~2b45e4.md) — Returns the current state of a stream.
