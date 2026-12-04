---
title: "CMSEncoderCopySignerTimestampWithPolicy(_:_:_:_:)"
path: /documentation/security/cmsencodercopysignertimestampwithpolicy(_:_:_:_:)
url: https://developer.apple.com/documentation/security/cmsencodercopysignertimestampwithpolicy(_:_:_:_:)
kind: func
module: Security
platforms: "macOS 10.10+"
---

# CMSEncoderCopySignerTimestampWithPolicy(_:_:_:_:)

*Function*

Returns the timestamp of a signer of a CMS message using a particular policy, if present.

**Availability:** macOS 10.10+

```swift
func CMSEncoderCopySignerTimestampWithPolicy(_ cmsEncoder: CMSEncoder, _ timeStampPolicy: CFTypeRef?, _ signerIndex: Int, _ timestamp: UnsafeMutablePointer<CFAbsoluteTime>) -> OSStatus
```

## Parameters

- `cmsEncoder`: A CMSEncoder reference returned by the [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) function.
- `timeStampPolicy`: A timestamp policy. Specify `NULL` (or use the [`CMSEncoderCopySignerTimestamp(_:_:_:)`](cmsencodercopysignertimestamp(______)~1d2552.md) function instead) to get the default, which is a policy using [`kSecPolicyAppleTimeStamping`](ksecpolicyappletimestamping.md). See [Policies](policies.md) in [Certificate, Key, and Trust Services](certificate-key-and-trust-services.md) for more about policies.
- `signerIndex`: A number indicating which signer to examine. Signer index numbers start with 0. Use the [`CMSDecoderGetNumSigners(_:_:)`](cmsdecodergetnumsigners(____)~27f802.md) function to determine the total number of signers for a message.
- `timestamp`: The address of an absolute time value where the result should be stored.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).
