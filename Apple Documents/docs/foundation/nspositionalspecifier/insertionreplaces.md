---
title: "insertionReplaces"
path: /documentation/foundation/nspositionalspecifier/insertionreplaces
url: https://developer.apple.com/documentation/foundation/nspositionalspecifier/insertionreplaces
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# insertionReplaces

*Instance Property*

Returns a Boolean value that indicates whether evaluation has been successful and the object to be inserted should actually replace the keyed, indexed object in the insertion container.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var insertionReplaces: Bool { get }
```

## Return Value

[`true`](../../swift/true.md) if evaluation has been successful and the object to be inserted should actually replace the keyed, indexed object in the insertion container, instead of being inserted before it; [`false`](../../swift/false.md) otherwise.

## Discussion

If this object has never been evaluated, evaluation is attempted.

## See Also

### Accessing information about a positional specifier

- [`insertionContainer`](insertioncontainer.md) — Returns the container in which the new or copied object or objects should be placed.
- [`insertionIndex`](insertionindex.md) — Returns an insertion index that indicates where the new or copied object or objects should be placed.
- [`insertionKey`](insertionkey.md) — Returns the key that identifies the relationship into which the new or copied object or objects should be inserted.
- [`objectSpecifier`](objectspecifier.md) — Returns the object specifier specified at initialization time.
- [`position`](position.md) — Returns the insertion position specified at initialization time.
- [`setInsertionClassDescription(_:)`](setinsertionclassdescription(__)~3fe046.md) — Sets the class description for the object or objects to be inserted.
