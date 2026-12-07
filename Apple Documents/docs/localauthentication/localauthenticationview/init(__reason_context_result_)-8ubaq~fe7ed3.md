---
title: "init(_:reason:context:result:)"
path: /documentation/localauthentication/localauthenticationview/init(_:reason:context:result:)-8ubaq
url: https://developer.apple.com/documentation/localauthentication/localauthenticationview/init(_:reason:context:result:)-8ubaq
kind: init
module: LocalAuthentication
platforms: "macOS 13.0+"
---

# init(_:reason:context:result:)

*Initializer*

Creates a local authentication view with a title.

**Availability:** macOS 13.0+

```swift
@MainActor @preconcurrency init<S>(_ title: S, reason: Text, context: LAContext? = nil, result: @escaping (Result<Void, any Error>) -> Void) where Label == Text, S : StringProtocol
```

## Parameters

- `title`: A title that displays below the authentication view.
- `reason`: A localized reason that describes why your app presents an authentication prompt to the user.
- `context`: A context used to evaluate authentication policies. If `nil`, the system creates one.
- `result`: A closure to call when the authentication succeeds or fails.

  - **`result`**: A [`Result`](../../swift/result.md) instance that indicates success or failure with a reason.

## See Also

### Authenticating with an implicit context

- [`init(reason:context:result:label:)`](init(reason_context_result_label_)~2fdb84.md) — Creates a local authentication view.
- [`init(_:reason:context:result:)`](init(__reason_context_result_)-917ds~8012e7.md) — Creates a local authentication view with a localizable title.
- [`init(_:reason:context:result:)`](init(__reason_context_result_)-4pkpi~185584.md) — Creates a local authentication view with a title text view.
