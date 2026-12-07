---
title: "CharacterClass"
path: /documentation/regexbuilder/characterclass
url: https://developer.apple.com/documentation/regexbuilder/characterclass
kind: struct
module: RegexBuilder
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# CharacterClass

*Structure*

A class of characters that match in a regex.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct CharacterClass
```

## Overview

A character class can represent individual characters, a group of characters, the set of character that match some set of criteria, or a set algebraic combination of all of the above.

## Topics

### Instance Properties

- [`inverted`](characterclass/inverted.md) — A character class that matches any character that does not match this character class.

### Instance Methods

- [`intersection(_:)`](characterclass/intersection(__)~702b8e.md) — Returns a character class from the intersection of this class and the given class.
- [`subtracting(_:)`](characterclass/subtracting(__)~16d7a3.md) — Returns a character class by subtracting the given class from this class.
- [`symmetricDifference(_:)`](characterclass/symmetricdifference(__)~01860a.md) — Returns a character class matching elements in one or the other, but not both, of this class and the given class.
- [`union(_:)`](characterclass/union(__)~601923.md) — Returns a character class from the union of this class and the given class.

### Type Methods

- [`generalCategory(_:)`](characterclass/generalcategory(__)~93b0bc.md) — Returns a character class that matches any element with the given Unicode general category.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`RegexComponent`](../swift/regexcomponent.md) — A type that represents a regular expression.

## See Also

### Components

- [`Anchor`](anchor.md) — A regex component that matches a specific condition at a particular position in an input string.
- [`Lookahead`](lookahead.md) — A regex component that allows a match to continue only if its contents match at the given location.
- [`NegativeLookahead`](negativelookahead.md) — A regex component that allows a match to continue only if its contents do not match at the given location.
- [`ChoiceOf`](choiceof.md) — A regex component that chooses exactly one of its constituent regex components when matching.
