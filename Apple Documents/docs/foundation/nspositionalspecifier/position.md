---
title: "position"
path: /documentation/foundation/nspositionalspecifier/position
url: https://developer.apple.com/documentation/foundation/nspositionalspecifier/position
kind: property
module: Foundation
platforms: "macOS 10.5+"
---

# position

*Instance Property*

Returns the insertion position specified at initialization time.

**Availability:** macOS 10.5+

```swift
var position: NSPositionalSpecifier.InsertionPosition { get }
```

## Return Value

An insertion position.

## See Also

### Accessing information about a positional specifier

- [`insertionContainer`](insertioncontainer.md) — Returns the container in which the new or copied object or objects should be placed.
- [`insertionIndex`](insertionindex.md) — Returns an insertion index that indicates where the new or copied object or objects should be placed.
- [`insertionKey`](insertionkey.md) — Returns the key that identifies the relationship into which the new or copied object or objects should be inserted.
- [`insertionReplaces`](insertionreplaces.md) — Returns a Boolean value that indicates whether evaluation has been successful and the object to be inserted should actually replace the keyed, indexed object in the insertion container.
- [`objectSpecifier`](objectspecifier.md) — Returns the object specifier specified at initialization time.
- [`setInsertionClassDescription(_:)`](setinsertionclassdescription(__)~3fe046.md) — Sets the class description for the object or objects to be inserted.
