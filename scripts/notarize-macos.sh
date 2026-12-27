#!/usr/bin/env bash
# Notarizes a signed HiTechCloudMail.app or disk image with Apple and staples the ticket to it,
# so it opens on any Mac without a warning, even offline.
# Signs in to Apple with an App Store Connect API key when HITECHCLOUD_MAIL_NOTARY_KEY (the .p8
# file), HITECHCLOUD_MAIL_NOTARY_KEY_ID and HITECHCLOUD_MAIL_NOTARY_ISSUER are set, as the release workflow
# does (.github/workflows/macos.yml). Otherwise with the notarytool keychain profile in
# HITECHCLOUD_MAIL_NOTARY_PROFILE (default: hitechcloud-mail); make one with
# `xcrun notarytool store-credentials hitechcloud-mail --apple-id <id> --team-id <team>`.
set -euo pipefail
TARGET="$1"
if [ -n "${HITECHCLOUD_MAIL_NOTARY_KEY:-}" ]; then
  : "${HITECHCLOUD_MAIL_NOTARY_KEY_ID:?HITECHCLOUD_MAIL_NOTARY_KEY_ID is not set}"
  : "${HITECHCLOUD_MAIL_NOTARY_ISSUER:?HITECHCLOUD_MAIL_NOTARY_ISSUER is not set}"
  AUTH=(--key "$HITECHCLOUD_MAIL_NOTARY_KEY" --key-id "$HITECHCLOUD_MAIL_NOTARY_KEY_ID" --issuer "$HITECHCLOUD_MAIL_NOTARY_ISSUER")
else
  AUTH=(--keychain-profile "${HITECHCLOUD_MAIL_NOTARY_PROFILE:-hitechcloud-mail}")
fi
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# An app goes up zipped; a disk image as it is.
case "$TARGET" in
  *.app)
    UPLOAD="$WORK/$(basename "$TARGET" .app).zip"
    ditto -c -k --keepParent "$TARGET" "$UPLOAD"
    ;;
  *) UPLOAD="$TARGET" ;;
esac

echo "Notarizing $(basename "$TARGET") (usually a minute or two)…"
RESULT="$(xcrun notarytool submit "$UPLOAD" "${AUTH[@]}" --wait --timeout 30m --output-format json)"
STATUS="$(printf '%s' "$RESULT" | python3 -c 'import json,sys; print(json.load(sys.stdin).get("status",""))')"
ID="$(printf '%s' "$RESULT" | python3 -c 'import json,sys; print(json.load(sys.stdin).get("id",""))')"
if [ "$STATUS" != "Accepted" ]; then
  echo "Apple did not accept $(basename "$TARGET"): ${STATUS:-no answer}. Its log:" >&2
  [ -n "$ID" ] && xcrun notarytool log "$ID" "${AUTH[@]}" >&2 || true
  exit 1
fi
xcrun stapler staple "$TARGET" >/dev/null
echo "Notarized and stapled $(basename "$TARGET")"
