---
title: "prefix(while:)"
path: /documentation/combine/publishers/sequence/prefix(while:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/prefix(while:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# prefix(while:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func prefix(while predicate: (Elements.Element) -> Bool) -> Publishers.Sequence<[Elements.Element], Failure>
```

## See Also

### Applying sequence operations to elements

- [`dropFirst(_:)`](dropfirst(__)~dcd204.md)
- [`drop(while:)`](drop(while_)~ca523a.md)
- [`append(_:)`](append(__)-45rm8~0026a9.md)
- [`append(_:)`](append(__)-3dj6k~ed7d05.md)
- [`append(_:)`](append(__)-2knh4~bdbfc5.md)
- [`prepend(_:)`](prepend(__)-1r564~762ceb.md)
- [`prepend(_:)`](prepend(__)-71f7p~f3ef14.md)
- [`prepend(_:)`](prepend(__)-2ros1~461a48.md)
- [`prefix(_:)`](prefix(__)~0c90e3.md)
