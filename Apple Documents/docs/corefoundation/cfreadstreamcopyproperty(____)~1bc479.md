---
title: "CFReadStreamCopyProperty(_:_:)"
path: /documentation/corefoundation/cfreadstreamcopyproperty(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfreadstreamcopyproperty(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFReadStreamCopyProperty(_:_:)

*Function*

Returns the value of a property for a stream.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFReadStreamCopyProperty(_ stream: CFReadStream!, _ propertyName: CFStreamPropertyKey!) -> CFTypeRef!
```

## Parameters

- `stream`: The stream to examine.
- `propertyName`: The name of the stream property to obtain. The available properties for standard Core Foundation streams are listed in [CFStream](cfstream.md).

## Return Value

The value of the property `propertyName`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

Each type of stream can define a set of properties that either describe or configure individual streams. A property can be any information about a stream, other than the actual data the stream handles. Examples include the headers from an HTTP transmission, the expected number of bytes, file permission information, and so on. Use [`CFReadStreamSetProperty(_:_:_:)`](cfreadstreamsetproperty(______)~eb1035.md) to modify the value of a property, although some properties are read-only.

## See Also

### Examining Stream Properties

- [`CFReadStreamGetBuffer(_:_:_:)`](cfreadstreamgetbuffer(______)~e3544d.md) — Returns a pointer to a stream’s internal buffer of unread data, if possible.
- [`CFReadStreamCopyError(_:)`](cfreadstreamcopyerror(__)~c9fc1b.md) — Returns the error associated with a stream.
- [`CFReadStreamGetError(_:)`](cfreadstreamgeterror(__)~f1abd4.md) — Returns the error status of a stream. *(deprecated)*
- [`CFReadStreamGetStatus(_:)`](cfreadstreamgetstatus(__)~8f5411.md) — Returns the current state of a stream.
- [`CFReadStreamHasBytesAvailable(_:)`](cfreadstreamhasbytesavailable(__)~fc4aef.md) — Returns a Boolean value that indicates whether a readable stream has data that can be read without blocking.
