---
title: "pushHandler(_:)"
path: /documentation/swiftui/controlwidgetconfiguration/pushhandler(_:)
url: https://developer.apple.com/documentation/swiftui/controlwidgetconfiguration/pushhandler(_:)
kind: method
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+"
---

# pushHandler(_:)

*Instance Method*

Register a type that can handle push tokens changing for controls of this type.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 26.0+, watchOS 26.0+

```swift
@MainActor @preconcurrency func pushHandler(_ pushHandlerType: any ControlPushHandler.Type) -> some ControlWidgetConfiguration

```

## Parameters

- `pushHandlerType`: The type of the object that can handle push tokens you use to update the control with push notifications.

## Overview

Use this to opt your control into using push notifications.

If you have multiple control types, you can choose to use the same push handler type for those control types.

When the push configuration of your controls changes, each handler type will be instantiated and [`pushTokensDidChange(controls:)`](../../widgetkit/controlpushhandler/pushtokensdidchange(controls_)~e771d1.md) will be called.
