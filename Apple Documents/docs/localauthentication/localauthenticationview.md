---
title: "LocalAuthenticationView"
path: /documentation/localauthentication/localauthenticationview
url: https://developer.apple.com/documentation/localauthentication/localauthenticationview
kind: struct
module: LocalAuthentication
platforms: "macOS 13.0+"
---

# LocalAuthenticationView

*Structure*

A SwiftUI view that displays an authentication interface.

**Availability:** macOS 13.0+

```swift
@MainActor @preconcurrency struct LocalAuthenticationView<Label> where Label : View
```

## Overview

Use a [`LocalAuthenticationView`](localauthenticationview.md) to display a view that prompts users to authenticate with the app. The view visually represents the state of an [`LAPolicy`](lapolicy.md) evaluation from the [`Local Authentication`](../localauthentication.md) framework.

The following shows a [`LocalAuthenticationView`](localauthenticationview.md) in a Mac app with an implicit [`LAContext`](lacontext.md) instance:

```swift
var body: some View {
    LocalAuthenticationView(
        "Continue with Touch ID",
        reason: Text("Access sandcastle competition designs")
    ) { result in
        switch result {
        case .success:
            print("Authorized")
        case .failure(let error):
            print("Authorization failed: \(error)")
        }
    }
    .controlSize(.large)
}
```

If your app’s authorization flow reuses an existing [`LAContext`](lacontext.md), pass it as part of initializing a [`LocalAuthenticationView`](localauthenticationview.md) and call its [`evaluatePolicy(_:localizedReason:reply:)`](lacontext/evaluatepolicy(__localizedreason_reply_)~b3f4d8.md) method after the view appears.

## Topics

### Authenticating with an implicit context

- [`init(reason:context:result:label:)`](localauthenticationview/init(reason_context_result_label_)~2fdb84.md) — Creates a local authentication view.
- [`init(_:reason:context:result:)`](localauthenticationview/init(__reason_context_result_)-8ubaq~fe7ed3.md) — Creates a local authentication view with a title.
- [`init(_:reason:context:result:)`](localauthenticationview/init(__reason_context_result_)-917ds~8012e7.md) — Creates a local authentication view with a localizable title.
- [`init(_:reason:context:result:)`](localauthenticationview/init(__reason_context_result_)-4pkpi~185584.md) — Creates a local authentication view with a title text view.

### Authenticating with a context you supply

- [`init(_:context:)`](localauthenticationview/init(__context_)-9xeoo~c5a2da.md) — Creates a local authentication view with a required context.
- [`init(context:label:)`](localauthenticationview/init(context_label_)~c819be.md) — Creates a local authentication view with a label and required context.
- [`init(_:context:)`](localauthenticationview/init(__context_)-676qx~c3e98d.md) — Creates a local authentication view with a localizable title and required context.

### Initializers

- [`init(_:context:)`](localauthenticationview/init(__context_)-7ejbu~e0e80a.md) — Creates a new view and pairs it with the specified authentication context.
- [`init(_:reason:context:result:)`](localauthenticationview/init(__reason_context_result_)-88u6u~972434.md) — Creates a new `LocalAuthenticationView`.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`View`](../swiftui/view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.
