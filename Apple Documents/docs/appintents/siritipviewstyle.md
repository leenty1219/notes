---
title: "SiriTipViewStyle"
path: /documentation/appintents/siritipviewstyle
url: https://developer.apple.com/documentation/appintents/siritipviewstyle
kind: struct
module: AppIntents
platforms: "iOS 16.0+, iPadOS 16.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# SiriTipViewStyle

*Structure*

The styles to apply to the tip views you use to display spoken phrases.

**Availability:** iOS 16.0+, iPadOS 16.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct SiriTipViewStyle
```

## Overview

Specify a [`SiriTipViewStyle`](siritipviewstyle.md) value when you add a [`SiriTipUIView`](siritipuiview.md) or [`SiriTipView`](siritipview.md) type to your interface. For the [`SiriTipView`](siritipview.md) type, specify the style using the [`siriTipViewStyle(_:)`](../swiftui/view/siritipviewstyle(__)~def421.md) modifier.

## Topics

### Getting the styles

- [`automatic`](siritipviewstyle/automatic.md)
- [`dark`](siritipviewstyle/dark.md)
- [`light`](siritipviewstyle/light.md)

## See Also

### Tip views

- [`SiriTipUIView`](siritipuiview.md) — A view that displays the phrase a person uses to invoke an App Shortcut.
- [`SiriTipView`](siritipview.md) — A SwiftUI view that displays the phrase someone uses to invoke an App Shortcut.
