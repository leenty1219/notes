---
title: "FindContext"
path: /documentation/swiftui/findcontext
url: https://developer.apple.com/documentation/swiftui/findcontext
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# FindContext

*Structure*

The status of the find navigator for views which support text editing.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct FindContext
```

## Overview

Views which support text editing can use this information to implement a a find navigator that is controlled using the modifiers used for controlling the find navigator throughout the rest of SwiftUI.

For example, the following shows a minimal find navigator implementation driven by the find context which falls back to local state if no `isPresented` binding is provided:

```swift
struct FindNavigatorDrivenTextInput: View {
    @State private var text: String = ""
    @State private var showFindNavigator = false
    @Environment(\.findContext) var findContext
    var body: some View {
        MyTextInputView(text: $text)
            .overlay(alignment: .topTrailing) {
                if let context = findContext &&
                    context.isPresented?.wrappedValue ?? showFindNavigator
                {
                    HStack {
                        FindInputView(text: text)
                        if context.allowedOperations == .findAndReplace {
                            ReplaceInputView(text: $text)
                        }
                        Button("Close") {
                            context.isPresented?.wrappedValue = false
                            showFindNavigator = false
                        }
                    }
                } else {
                    Button("Show Find Navigator") {
                        context.isPresented?.wrappedValue = true
                        showFindNavigator = true
                    }
                }
            }
    }
}
```

## Topics

### Instance Properties

- [`isPresented`](findcontext/ispresented.md) — A binding controlling if the find navigator is presented, or nil if no binding has been provided via the [`findNavigator(isPresented:)`](view/findnavigator(ispresented_)~399a97.md) modifier.
- [`supportsReplace`](findcontext/supportsreplace.md) — If the find navigators in this context should support replacing.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Searching for text in a view

- [`findNavigator(isPresented:)`](view/findnavigator(ispresented_)~399a97.md) — Programmatically presents the find and replace interface for text editor views.
- [`findDisabled(_:)`](view/finddisabled(__)~573cfc.md) — Prevents find and replace operations in a text editor.
- [`replaceDisabled(_:)`](view/replacedisabled(__)~21af97.md) — Prevents replace operations in a text editor.
