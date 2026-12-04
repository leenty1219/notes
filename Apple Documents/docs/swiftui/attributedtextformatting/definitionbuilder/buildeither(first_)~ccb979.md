---
title: "buildEither(first:)"
path: /documentation/swiftui/attributedtextformatting/definitionbuilder/buildeither(first:)
url: https://developer.apple.com/documentation/swiftui/attributedtextformatting/definitionbuilder/buildeither(first:)
kind: method
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# buildEither(first:)

*Type Method*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@export(implementation) static func buildEither<T, F>(first: T) -> _ConditionalContent<T, F> where Scope == T.Scope, T : AttributedTextFormattingDefinition, F : AttributedTextFormattingDefinition, T.Scope == F.Scope
```
