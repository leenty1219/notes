---
title: "init(reason:context:result:label:)"
path: /documentation/localauthentication/localauthenticationview/init(reason:context:result:label:)
url: https://developer.apple.com/documentation/localauthentication/localauthenticationview/init(reason:context:result:label:)
kind: init
module: LocalAuthentication
platforms: "macOS 13.0+"
---

# init(reason:context:result:label:)

*Initializer*

Creates a local authentication view.

**Availability:** macOS 13.0+

```swift
@MainActor @preconcurrency init(reason: Text, context: LAContext? = nil, result: @escaping (Result<Void, any Error>) -> Void, @ViewBuilder label: () -> Label)
```

## Parameters

- `reason`: A localized reason that describes why your app presents an authentication prompt to the user.
- `context`: A context used to evaluate authentication policies. If `nil`, the system creates one.
- `result`: A closure to call when the authentication succeeds or fails.

  - **`result`**: A [`Result`](../../swift/result.md) instance that indicates success or failure with a reason.
- `label`: A label that displays below the authentication view.

## See Also

### Authenticating with an implicit context

- [`init(_:reason:context:result:)`](init(__reason_context_result_)-8ubaq~fe7ed3.md) — Creates a local authentication view with a title.
- [`init(_:reason:context:result:)`](init(__reason_context_result_)-917ds~8012e7.md) — Creates a local authentication view with a localizable title.
- [`init(_:reason:context:result:)`](init(__reason_context_result_)-4pkpi~185584.md) — Creates a local authentication view with a title text view.
