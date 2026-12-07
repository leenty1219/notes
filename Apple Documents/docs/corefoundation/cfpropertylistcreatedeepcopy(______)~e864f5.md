---
title: "CFPropertyListCreateDeepCopy(_:_:_:)"
path: /documentation/corefoundation/cfpropertylistcreatedeepcopy(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpropertylistcreatedeepcopy(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPropertyListCreateDeepCopy(_:_:_:)

*Function*

Recursively creates a copy of a given property list.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPropertyListCreateDeepCopy(_ allocator: CFAllocator!, _ propertyList: CFPropertyList!, _ mutabilityOption: CFOptionFlags) -> CFPropertyList!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new property list. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `propertyList`: The property list to copy. This may be any of the standard property list objects, for example a CFArray or a CFDictionary object.
- `mutabilityOption`: A constant that specifies the degree of mutability of the returned property list. See [Property List Mutability Options](property_list_mutability_options.md) for descriptions of possible values.

## Return Value

A new property list that is a copy of `propertyList`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

Recursively creates a copy of the given property list so nested arrays and dictionaries are copied as well as the top-most container.

## See Also

### Creating a Property List

- [`CFPropertyListCreateWithData(_:_:_:_:_:)`](cfpropertylistcreatewithdata(__________)~5850e0.md) — Creates a property list from a given CFData object.
- [`CFPropertyListCreateWithStream(_:_:_:_:_:_:)`](cfpropertylistcreatewithstream(____________)~c8d580.md) — Create and return a property list with a CFReadStream input.
- [`CFPropertyListCreateFromXMLData(_:_:_:_:)`](cfpropertylistcreatefromxmldata(________)~5ca43e.md) — Creates a property list using the specified XML or binary property list data. *(deprecated)*
- [`CFPropertyListCreateFromStream(_:_:_:_:_:_:)`](cfpropertylistcreatefromstream(____________)~d8bf71.md) — Creates a property list using data from a stream. *(deprecated)*
