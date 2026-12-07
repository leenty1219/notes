---
title: "Password use in web browsers"
path: /documentation/authenticationservices/password-use-in-web-browsers
url: https://developer.apple.com/documentation/authenticationservices/password-use-in-web-browsers
kind: collectionGroup
module: Authentication Services
---

# Password use in web browsers

*API Collection*

Register and authenticate website users by using passwords.

## Overview

If your browser app uses [`WKWebView`](../webkit/wkwebview.md) to display web content, [`WebKit`](../webkit.md) automatically handles `WebAuthentication` challenges in webpages and requests credentials from the person using the browser. If your browser app uses an alternative web browser engine — for example, an alternate browser engine for iPhone that you write using [`BrowserEngineKit`](../browserenginekit.md) — when the website makes a `WebAuthentication` challenge, use [`ASAuthorizationController`](asauthorizationcontroller.md) to discover and use credentials to respond to the challenge.  [`ASAuthorizationController`](asauthorizationcontroller.md) works with passwords the system stores on the keychain or that third-party credential managers control.

## Topics

### Website authorization

- [`ASAuthorizationWebBrowserPublicKeyCredentialManager`](asauthorizationwebbrowserpublickeycredentialmanager.md) — A class that you use to request access to a person’s passkeys in a web browser, and that reports on the access status.

### Website authentication requests

- [`ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialAssertionRequest`](asauthorizationwebbrowsersecuritykeypublickeycredentialassertionrequest.md) — An interface you use to respond to authentication challenges in a web browser.
- [`ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialRegistrationRequest`](asauthorizationwebbrowsersecuritykeypublickeycredentialregistrationrequest.md) — An interface you use to respond to password-creation challenges in a web browser.

### Website credential providers

- [`ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialProvider`](asauthorizationwebbrowsersecuritykeypublickeycredentialprovider-8xc1s.md) — A protocol for creating passkey requests.

## See Also

### Passwords

- [Password AutoFill](../security/password-autofill.md) — Streamline your app’s login and onboarding procedures.
- [`ASAuthorizationPasswordProvider`](asauthorizationpasswordprovider.md) — A mechanism for generating requests to perform keychain credential sharing.
- [`ASPasswordCredential`](aspasswordcredential.md) — A password credential.
