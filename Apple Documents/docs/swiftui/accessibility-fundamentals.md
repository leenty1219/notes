---
title: "Accessibility fundamentals"
path: /documentation/swiftui/accessibility-fundamentals
url: https://developer.apple.com/documentation/swiftui/accessibility-fundamentals
kind: collectionGroup
module: SwiftUI
---

# Accessibility fundamentals

*API Collection*

Make your SwiftUI apps accessible to everyone, including people with disabilities.

## Overview

Like all Apple UI frameworks, SwiftUI comes with built-in accessibility support. The framework introspects common elements like navigation views, lists, text fields, sliders, buttons, and so on, and provides basic accessibility labels and values by default. You don’t have to do any extra work to enable these standard accessibility features.

![](https://developer.apple.com/images/com.apple.SwiftUI/accessibility-fundamentals-hero@2x.png)

SwiftUI also provides tools to help you enhance the accessibility of your app. To find out what enhancements you need, try using your app with accessibility features like VoiceOver, Voice Control, and Switch Control, or get feedback from users of your app that regularly use these features. Then use the accessibility view modifiers that SwiftUI provides to improve the experience. For example, you can explicitly add accessibility labels to elements in your UI using the [`accessibilityLabel(_:)`](view/accessibilitylabel(__)~356629.md) or the [`accessibilityValue(_:)`](view/accessibilityvalue(__)~be4306.md) view modifier.

Customize your use of accessibility modifiers for all the platforms that your app runs on. For example, you may need to adjust the accessibility elements for a companion Apple Watch app that shares a common code base with an iOS app. If you integrate AppKit or UIKit controls in SwiftUI, expose any accessibility labels and make them accessible from your [`NSViewRepresentable`](nsviewrepresentable.md) or [`UIViewRepresentable`](uiviewrepresentable.md) views, or provide custom accessibility information if the underlying accessibility labels aren’t available.

For design guidance, see [Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility) in the Human Interface Guidelines.

## Topics

### Essentials

- [Creating accessible views](creating-accessible-views.md) — Make your app accessible to everyone by applying accessibility modifiers to your SwiftUI views.

### Creating accessible elements

- [`accessibilityElement(children:)`](view/accessibilityelement(children_)~6824e6.md) — Creates a new accessibility element, or modifies the [`AccessibilityChildBehavior`](accessibilitychildbehavior.md) of the existing accessibility element.
- [`accessibilityChildren(children:)`](view/accessibilitychildren(children_)~78c0c0.md) — Replaces the existing accessibility element’s children with one or more new synthetic accessibility elements.
- [`accessibilityRepresentation(representation:)`](view/accessibilityrepresentation(representation_)~6560e2.md) — Replaces one or more accessibility elements for this view with new accessibility elements.
- [`AccessibilityChildBehavior`](accessibilitychildbehavior.md) — Defines the behavior for the child elements of the new parent element.

### Identifying elements

- [`accessibilityIdentifier(_:)`](view/accessibilityidentifier(__)~8d7696.md) — Uses the string you specify to identify the view.
- [`accessibilityIdentifier(_:isEnabled:)`](view/accessibilityidentifier(__isenabled_)~7ac0dd.md) — Uses the string you specify to identify the view.

### Hiding elements

- [`accessibilityHidden(_:)`](view/accessibilityhidden(__)~1eb824.md) — Specifies whether to hide this view from system accessibility features.
- [`accessibilityHidden(_:isEnabled:)`](view/accessibilityhidden(__isenabled_)~0ab7ff.md) — Specifies whether to hide this view from system accessibility features.

### Supporting types

- [`AccessibilityTechnologies`](accessibilitytechnologies.md) — Accessibility technologies available to the system.
- [`AccessibilityAttachmentModifier`](accessibilityattachmentmodifier.md) — A view modifier that adds accessibility properties to the view

## See Also

### Accessibility

- [Accessible appearance](accessible-appearance.md) — Enhance the legibility of content in your app’s interface.
- [Accessible controls](accessible-controls.md) — Improve access to actions that your app can undertake.
- [Accessible descriptions](accessible-descriptions.md) — Describe interface elements to help people understand what they represent.
- [Accessible navigation](accessible-navigation.md) — Enable users to navigate to specific user interface elements using rotors.
