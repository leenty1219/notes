---
title: "init(_:)"
path: /documentation/swiftui/accessibilityactioncategory/init(_:)
url: https://developer.apple.com/documentation/swiftui/accessibilityactioncategory/init(_:)
kind: init
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(_:)

*Initializer*

Creates a custom action category labeled by `nameResource`.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
@export(implementation) init(_ nameResource: LocalizedStringResource)
```

## Discussion

Extension AccessibilityActionCategory { static let table = AccessibilityActionCategory(“Table Options”) }

var body: some View { TableCellView() .accessibilityActions(category: .table) { ForEach(tableCellActions) { action in Button(action.title) { action() } } } }

- Parameter:

  - nameResource: The name for the category of the accessibility actions.
