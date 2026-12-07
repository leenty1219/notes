---
title: "CFXMLCreateStringByUnescapingEntities(_:_:_:)"
path: /documentation/corefoundation/cfxmlcreatestringbyunescapingentities(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfxmlcreatestringbyunescapingentities(_:_:_:)
kind: func
module: Core Foundation
platforms: "macOS"
---

# CFXMLCreateStringByUnescapingEntities(_:_:_:)

*Function*

Given a CFString object containing XML source with escaped entities, returns a string with specified XML entities unescaped.

**Availability:** macOS

```swift
func CFXMLCreateStringByUnescapingEntities(_ allocator: CFAllocator!, _ string: CFString!, _ entitiesDictionary: CFDictionary!) -> CFString!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `string`: Any CFString object that may contain XML source. This function translates any entity that is mapped to an substring in `entitiesDictionary` to the specified substring.
- `entitiesDictionary`: Specifies the entities to be replaced. Dictionary keys should be the entity names (for example, “para” for ¶), and the values should be CFString objects containing the expansion. Pass `NULL` to indicate no entities other than the standard five.

## Return Value

A CFString object derived from `string` with entities identified in `entitiesDictionary` unescaped to their corresponding substrings. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

The standard five predefined entities are automatically supported.

As an example of using this function, say you apply this function to string “Refer to ¶ 5 of the contract” with a key of “para” mapped to “¶” in `entitiesDictionary`. The resulting string is “Refer to ¶ 5 of the contract”.

> **Note**
>
>  Currently, only the standard predefined entities are supported; passing `NULL` for `entitiesDictionary` is sufficient.

## See Also

### CFXMLTree Miscellaneous Functions

- [`CFXMLCreateStringByEscapingEntities(_:_:_:)`](cfxmlcreatestringbyescapingentities(______)~797187.md) — Given a CFString object containing XML source with unescaped entities, returns a string with specified XML entities escaped.
