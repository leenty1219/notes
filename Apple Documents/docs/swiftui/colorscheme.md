---
title: "ColorScheme"
path: /documentation/swiftui/colorscheme
url: https://developer.apple.com/documentation/swiftui/colorscheme
kind: enum
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ColorScheme

*Enumeration*

The possible color schemes, corresponding to the light and dark appearances.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum ColorScheme
```

## Overview

You receive a color scheme value when you read the [`colorScheme`](environmentvalues/colorscheme.md) environment value. The value tells you if a light or dark appearance currently applies to the view. SwiftUI updates the value whenever the appearance changes, and redraws views that depend on the value. For example, the following [`Text`](text.md) view automatically updates when the user enables Dark Mode:

```swift
@Environment(\.colorScheme) private var colorScheme

var body: some View {
    Text(colorScheme == .dark ? "Dark" : "Light")
}
```

Set a preferred appearance for a particular view hierarchy to override the user’s Dark Mode setting using the [`preferredColorScheme(_:)`](view/preferredcolorscheme(__)~3c2c45.md) view modifier.

## Topics

### Getting color schemes

- [`ColorScheme.light`](colorscheme/light.md) — The color scheme that corresponds to a light appearance.
- [`ColorScheme.dark`](colorscheme/dark.md) — The color scheme that corresponds to a dark appearance.

### Creating a color scheme

- [`init(_:)`](colorscheme/init(__)~00a2b9.md) — Creates a color scheme from its user interface style equivalent.

### Supporting types

- [`PreferredColorSchemeKey`](preferredcolorschemekey.md) — A key for specifying the preferred color scheme.

## Relationships

### Conforms To

- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Detecting and requesting the light or dark appearance

- [`preferredColorScheme(_:)`](view/preferredcolorscheme(__)~3c2c45.md) — Sets the preferred color scheme for this presentation.
- [`colorScheme`](environmentvalues/colorscheme.md) — The color scheme of this environment.
