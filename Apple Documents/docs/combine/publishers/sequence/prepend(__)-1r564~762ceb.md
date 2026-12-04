---
title: "prepend(_:)"
path: /documentation/combine/publishers/sequence/prepend(_:)-1r564
url: https://developer.apple.com/documentation/combine/publishers/sequence/prepend(_:)-1r564
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# prepend(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func prepend<S>(_ elements: S) -> Publishers.Sequence<Elements, Failure> where S : Sequence, Elements.Element == S.Element
```

## See Also

### Applying sequence operations to elements

- [`dropFirst(_:)`](dropfirst(__)~dcd204.md)
- [`drop(while:)`](drop(while_)~ca523a.md)
- [`append(_:)`](append(__)-45rm8~0026a9.md)
- [`append(_:)`](append(__)-3dj6k~ed7d05.md)
- [`append(_:)`](append(__)-2knh4~bdbfc5.md)
- [`prepend(_:)`](prepend(__)-71f7p~f3ef14.md)
- [`prepend(_:)`](prepend(__)-2ros1~461a48.md)
- [`prefix(_:)`](prefix(__)~0c90e3.md)
- [`prefix(while:)`](prefix(while_)~c1b423.md)
