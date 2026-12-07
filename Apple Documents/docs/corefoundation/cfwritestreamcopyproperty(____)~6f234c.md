---
title: "CFWriteStreamCopyProperty(_:_:)"
path: /documentation/corefoundation/cfwritestreamcopyproperty(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfwritestreamcopyproperty(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFWriteStreamCopyProperty(_:_:)

*Function*

Returns the value of a property for a stream.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFWriteStreamCopyProperty(_ stream: CFWriteStream!, _ propertyName: CFStreamPropertyKey!) -> CFTypeRef!
```

## Parameters

- `stream`: The stream to examine.
- `propertyName`: The name of the stream property to obtain. The available properties for standard Core Foundation streams are listed in Stream Properties.

## Return Value

The value of the property `propertyName`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

Each type of stream can define a set of properties that either describe or configure individual streams. A property can be any interesting information about a stream. Examples include the headers from an HTTP transmission, the expected number of bytes, file permission information, and so on. Use [`CFWriteStreamSetProperty(_:_:_:)`](cfwritestreamsetproperty(______)~23feb8.md) to modify the value of a property, although some properties are read-only.

## See Also

### Examining Stream Properties

- [`CFWriteStreamCanAcceptBytes(_:)`](cfwritestreamcanacceptbytes(__)~0561ed.md) — Returns whether a writable stream can accept new data without blocking.
- [`CFWriteStreamCopyError(_:)`](cfwritestreamcopyerror(__)~386a29.md) — Returns the error associated with a stream.
- [`CFWriteStreamGetError(_:)`](cfwritestreamgeterror(__)~baf42d.md) — Returns the error status of a stream. *(deprecated)*
- [`CFWriteStreamGetStatus(_:)`](cfwritestreamgetstatus(__)~2b45e4.md) — Returns the current state of a stream.
