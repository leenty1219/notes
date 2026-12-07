---
title: "inverted"
path: /documentation/regexbuilder/characterclass/inverted
url: https://developer.apple.com/documentation/regexbuilder/characterclass/inverted
kind: property
module: RegexBuilder
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# inverted

*Instance Property*

A character class that matches any character that does not match this character class.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
var inverted: CharacterClass { get }
```

## Discussion

For example, you can use the `inverted` property to create a character class that excludes a specific group of characters:

```swift
let validCharacters = CharacterClass("a"..."z", .anyOf("-_"))
let invalidCharacters = validCharacters.inverted

let username = "user123"
if username.contains(invalidCharacters) {
    print("Invalid username: '\(username)'")
}
// Prints "Invalid username: 'user123'"
```
