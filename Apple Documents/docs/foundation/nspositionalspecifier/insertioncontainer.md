---
title: "insertionContainer"
path: /documentation/foundation/nspositionalspecifier/insertioncontainer
url: https://developer.apple.com/documentation/foundation/nspositionalspecifier/insertioncontainer
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# insertionContainer

*Instance Property*

Returns the container in which the new or copied object or objects should be placed.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var insertionContainer: Any? { get }
```

## Return Value

A container. Determined by evaluating the receiver.

## See Also

### Accessing information about a positional specifier

- [`insertionIndex`](insertionindex.md) — Returns an insertion index that indicates where the new or copied object or objects should be placed.
- [`insertionKey`](insertionkey.md) — Returns the key that identifies the relationship into which the new or copied object or objects should be inserted.
- [`insertionReplaces`](insertionreplaces.md) — Returns a Boolean value that indicates whether evaluation has been successful and the object to be inserted should actually replace the keyed, indexed object in the insertion container.
- [`objectSpecifier`](objectspecifier.md) — Returns the object specifier specified at initialization time.
- [`position`](position.md) — Returns the insertion position specified at initialization time.
- [`setInsertionClassDescription(_:)`](setinsertionclassdescription(__)~3fe046.md) — Sets the class description for the object or objects to be inserted.
