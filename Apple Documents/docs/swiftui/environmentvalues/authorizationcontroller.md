---
title: "authorizationController"
path: /documentation/swiftui/environmentvalues/authorizationcontroller
url: https://developer.apple.com/documentation/swiftui/environmentvalues/authorizationcontroller
kind: property
module: AuthenticationServices
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, watchOS 9.4+"
---

# authorizationController

*Instance Property*

A value provided in the SwiftUI environment that views can use to perform authorization requests.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, watchOS 9.4+

```swift
var authorizationController: AuthorizationController { get }
```

## Discussion

For example, you can perform authorization requests when the user taps a button:

```swift
struct AuthorizationControllerExample: View {
    @Environment(\.authorizationController) private var authorizationController

    var body: some View {
        Button("Sign In") {
            Task {
                do {
                    async let requests = authorizationRequests() // defined elsewhere
                    let result = try await authorizationController
                        .performRequests(requests)

                    switch result {
                    // code to handle the authorization result
                    }
                } catch {
                    // code to handle the authorization error
                }
            }
        }
    }
}
```

## See Also

### Authorizing and authenticating

- [`LocalAuthenticationView`](../../localauthentication/localauthenticationview.md) — A SwiftUI view that displays an authentication interface.
- [`SignInWithAppleButton`](../../authenticationservices/signinwithapplebutton.md) — A SwiftUI view that creates the Sign in with Apple button for display.
- [`signInWithAppleButtonStyle(_:)`](../view/signinwithapplebuttonstyle(__)~57da6e.md) — Sets the style used for displaying the control (see `SignInWithAppleButton.Style`).
- [`webAuthenticationSession`](webauthenticationsession.md) — A value provided in the SwiftUI environment that views can use to authenticate a user through a web service.
