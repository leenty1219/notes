---
title: "BorderedTableStyle"
path: /documentation/swiftui/borderedtablestyle
url: https://developer.apple.com/documentation/swiftui/borderedtablestyle
kind: struct
module: SwiftUI
platforms: "macOS 12.0+"
---

# BorderedTableStyle

*Structure*

The table style that describes the behavior and appearance of a table with standard border.

**Availability:** macOS 12.0+

```swift
nonisolated struct BorderedTableStyle
```

## Overview

You can also use [`bordered`](tablestyle/bordered.md) to construct this style.

## Topics

### Creating the table style

- [`init()`](borderedtablestyle/init().md) — Creates a default bordered table style, with alternating row backgrounds.
- [`init(alternatesRowBackgrounds:)`](borderedtablestyle/init(alternatesrowbackgrounds_)~3e2dd3.md) — Creates an inset table style with optional alternating row backgrounds. *(deprecated)*

## Relationships

### Conforms To

- [`TableStyle`](tablestyle.md) — A type that applies a custom appearance to all tables within a view.

## See Also

### Supporting types

- [`AutomaticTableStyle`](automatictablestyle.md) — The default table style in the current context.
- [`InsetTableStyle`](insettablestyle.md) — The table style that describes the behavior and appearance of a table with its content and selection inset from the table edges.
