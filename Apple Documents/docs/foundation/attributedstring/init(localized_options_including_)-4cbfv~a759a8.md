---
title: "init(localized:options:including:)"
path: /documentation/foundation/attributedstring/init(localized:options:including:)-4cbfv
url: https://developer.apple.com/documentation/foundation/attributedstring/init(localized:options:including:)-4cbfv
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(localized:options:including:)

*Initializer*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init<S>(localized resource: LocalizedStringResource, options: AttributedString.LocalizationOptions, including scope: KeyPath<AttributeScopes, S.Type>) where S : AttributeScope
```
