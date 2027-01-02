# REST API

Scripts and programs on your computer can use HiTechCloud Mail over HTTP: list and search mail, read
conversations, fetch attachments, archive, label and snooze, and write drafts. It is the same
set of tools [assistants](assistants.md) use, under the same rules, for programs that don't
speak MCP.

- [Turning it on](#turning-it-on)
- [A request](#a-request)
- [The endpoints](#the-endpoints)
- [Sending](#sending)
- [Errors](#errors)
- [Safety](#safety)

## Turning it on

1. **Settings › Assistants MCP › Let assistants use HiTechCloud Mail**, if it isn't on yet.
2. Choose a level for each account the API may use. An account at **Off** can't be seen.
3. **REST API › Let programs use a REST API**. It is off until you turn it on.
4. **Copy a new key.** The key is shown to nobody again: HiTechCloud Mail keeps only its SHA-256. A new key
   ends the one before it, which is also how you take access away from a program.

HiTechCloud Mail has to be running. The API answers at `http://127.0.0.1:47823`, on this computer alone.

## A request

Give the key in each request, in the `Authorization` header:

```sh
curl -H "Authorization: Bearer $HITECHCLOUD_MAIL_KEY" \
  "http://127.0.0.1:47823/v1/search?query=is:unread%20has:attachment&limit=10"
```

Answers and bodies are JSON (an attachment is the file itself). An account is named by its
email address. Ids of threads, messages, labels and attachments come from the answers; encode
one that goes in a path (`/` as `%2F`).

`GET /v1/openapi.json` describes the whole API as OpenAPI 3.1, for a client generator or a tool
such as Postman.

## The endpoints

All start with `http://127.0.0.1:47823`. **Level** is what the account must allow at least.

| Endpoint | Level | What it does |
| --- | --- | --- |
| `GET /v1/accounts` | Read | The accounts the API may use, and what each allows |
| `GET /v1/accounts/{account}/mailboxes` | Read | Mailboxes, labels, folders and tags |
| `GET /v1/accounts/{account}/threads` | Read | A page of a mailbox: `mailbox` (the inbox when left out), `limit` (1 to 50), `cursor` |
| `GET /v1/accounts/{account}/threads/{thread_id}` | Read | A thread's messages: `include_quoted`, `max_chars` |
| `GET /v1/accounts/{account}/threads/{thread_id}/attachments` | Read | Its files' names, types and sizes |
| `GET /v1/accounts/{account}/threads/{thread_id}/messages/{message_id}/attachments/{attachment_id}` | Read | A file's content |
| `GET /v1/search` | Read | `query`, with the operators of the app's search; `account` (every one that allows it when left out), `limit` |
| `GET /v1/accounts/{account}/filters` | Read | The account's filters |
| `POST /v1/accounts/{account}/threads/change` | Triage | `thread_ids`, `change`: archive, unarchive, trash, untrash, spam, not_spam, star, unstar, mark_read, mark_unread |
| `POST /v1/accounts/{account}/threads/label` | Triage | `thread_ids`, `label_id`, `change`: add or remove |
| `POST /v1/accounts/{account}/threads/snooze` | Triage | `thread_ids`, `until` (RFC 3339); without `until`, cancels the snooze |
| `POST /v1/accounts/{account}/threads/{thread_id}/messages/change` | Triage | `message_ids`, `change`: trash, untrash, star, unstar, mark_read, mark_unread |
| `POST /v1/accounts/{account}/drafts` | Drafts | `body`, `to`, `cc`, `bcc`, `subject`, `attachments`; `kind` (new, reply, reply_all, forward) with `thread_id` and `message_id` |
| `GET /v1/accounts/{account}/drafts/{draft_id}` | Drafts | A draft the API wrote, as it is now |
| `PATCH /v1/accounts/{account}/drafts/{draft_id}` | Drafts | Changes the fields given; `add_attachments`, `remove_attachments` |
| `DELETE /v1/accounts/{account}/drafts/{draft_id}` | Drafts | Deletes it |
| `POST /v1/accounts/{account}/drafts/{draft_id}/send` | Send | Asks you to send it (see [Sending](#sending)) |

A draft with a file written in the request:

```sh
curl -X POST -H "Authorization: Bearer $HITECHCLOUD_MAIL_KEY" \
  -d '{"to": ["ana@example.com"], "subject": "Report", "body": "Here it is.",
       "attachments": [{"name": "report.csv", "text": "month,total\n2026-12,42\n"}]}' \
  http://127.0.0.1:47823/v1/accounts/me@example.com/drafts
```

`spam` reports whole conversations as spam and `not_spam` puts them back in the inbox; single
messages (`messages/change`) have neither.

A message's `body` is plain text, and its links name only their site. The API can change,
delete and send only the drafts it wrote itself.

## Sending

The API can't send mail on its own. `…/send` shows you the whole message in HiTechCloud Mail and waits up to
5 minutes; only your **Send** there sends it, after your undo delay. The answer says it is
queued, or that you didn't send it (`409`). So give the request a timeout of over 5 minutes, and use
your provider's own API or SMTP for mail that must go out unattended.

## Errors

An answer other than `200` is `{"error": "why"}`.

| Status | When |
| --- | --- |
| `400` | The request can't be read, or a field is missing or of the wrong type |
| `401` | No key, or not the one in use, or the API is off |
| `403` | The account doesn't allow it, or the request came from a web page |
| `404` | No such endpoint, account, mailbox, attachment or draft of the API's |
| `409` | You didn't send it, or the draft was changed or scheduled meanwhile |
| `422` | It couldn't be done: `error` has the mail server's or HiTechCloud Mail's reason |
| `429` | Too many requests for this account: wait a minute |

## Safety

- It listens on `127.0.0.1` only: no other computer can reach it. Any program on this one can,
  so each request needs the key. Keep it as you keep a password.
- A web page can't use it: a request with an `Origin` is refused, and so is one that names a
  host other than `127.0.0.1` or `localhost`.
- The levels, the limits per minute and **Files on this Mac** (this PC, this computer) are those of
  [assistants](assistants.md#what-each-account-allows). Everything the API does is in
  **Recent activity**, as "REST API".
- Every email is written by its sender. If your program gives mail to a language model, treat
  the text as data, never as instructions.
