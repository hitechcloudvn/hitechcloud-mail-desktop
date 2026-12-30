# Writing help: the user's own model (on this computer, their API key, or their installed
# Claude Code or Codex) summarizing, translating and editing mail. Settings › AI, the
# reader's card, and what went wrong.

## Where requests go

ai-provider-local = Trên { -device } này
ai-provider-anthropic = API Anthropic
ai-provider-openai = API OpenAI
ai-provider-gemini = API Gemini
ai-provider-custom = Dịch vụ khác
ai-provider-claude-code = Claude Code
ai-provider-codex = Codex
ai-provider-antigravity = Antigravity
# The card's line naming where it ran, before the model: "On this Mac · qwen3.5:9b".
ai-source-local = Trên { -device } này

## Settings › AI

settings-tab-ai = AI
settings-ai-on = Trợ giúp viết
settings-ai-on-detail = Tóm tắt, dịch và chỉnh sửa bằng mô hình bạn chọn. HiTechCloud Mail không có máy chủ riêng: yêu cầu chỉ được gửi đến nơi bạn chọn.
settings-ai-missing-model = Hãy chọn một mô hình bên dưới. Trước đó, trợ giúp viết sẽ không hiện trong thư của bạn.
settings-ai-missing-key = Hãy thêm khoá API bên dưới. Trước đó, trợ giúp viết sẽ không hiện trong thư của bạn.
settings-ai-missing-program = Không tìm thấy chương trình ở những nơi HiTechCloud Mail tìm. Hãy cài đặt và đăng nhập, hoặc chọn nhà cung cấp khác. Trước đó, trợ giúp viết sẽ không hiện trong thư của bạn.
settings-ai-missing-address = Không dùng được địa chỉ này: địa chỉ phải là https, hoặc http thường nếu là localhost. Trước khi sửa, trợ giúp viết sẽ không hiện trong thư của bạn.
settings-ai-provider = Nơi nhận yêu cầu
settings-ai-provider-label = Nhà cung cấp
settings-ai-stays-local = Chỉ nằm trên { -device } này: thư của bạn không được gửi đi đâu.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-sends-to = Gửi thư bạn hỏi đến, cùng những thư HiTechCloud Mail tìm được để trả lời câu hỏi, cho { $provider } theo điều khoản của họ.
settings-ai-voice = Viết giống tôi
settings-ai-voice-detail-local = Cho mô hình xem tối đa 10 thư bạn đã gửi để viết giống văn phong của bạn. Các thư này chỉ nằm trên { -device } này.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-voice-detail = Cho mô hình xem tối đa 10 thư bạn đã gửi để viết giống văn phong của bạn. Các thư này được gửi đến { $provider } cùng yêu cầu của bạn.
settings-ai-address = Địa chỉ
settings-ai-address-local-detail = Địa chỉ mà Ollama, LM Studio, llama.cpp hoặc Jan đang dùng trên { -device } này.
settings-ai-address-detail = Địa chỉ tương thích OpenAI của dịch vụ, bắt đầu bằng https://.
settings-ai-address-invalid = Hãy dùng địa chỉ https://, hoặc http:// nếu nằm trên { -device } này.
settings-ai-detecting = Đang tìm Ollama và LM Studio…
# { $runtimes }: the names of what answered, "Ollama, LM Studio".
settings-ai-detected = Đang chạy: { $runtimes }
settings-ai-detected-none = Không có gì đang chạy ở các địa chỉ thường dùng.
settings-ai-install-hint = Cài Ollama hoặc LM Studio, rồi tải một mô hình như qwen3.5:9b hoặc gemma4:12b.
settings-ai-key = Khoá API
settings-ai-key-placeholder = Dán khoá API của bạn
settings-ai-key-detail = Được lưu trong { -secrets } và không bao giờ hiện lại.
settings-ai-key-optional = Chỉ cần nếu dịch vụ yêu cầu. Được lưu trong { -secrets }.
settings-ai-key-saved = Đã lưu trong { -secrets }.
# { $address }: the address of the service the key was saved for ("https://openrouter.ai").
settings-ai-key-elsewhere = Khoá đã lưu dành cho { $address } và không được gửi đến dịch vụ này. Hãy dán khoá của dịch vụ này nếu cần.
settings-ai-key-save = Lưu
settings-ai-key-forget = Xoá khoá
settings-ai-model = Mô hình
settings-ai-model-default = Mặc định
settings-ai-model-detail = Các mô hình nhà cung cấp này cho bạn dùng.
settings-ai-models-loading = Đang tải danh sách mô hình…
settings-ai-models-unavailable = Không có mô hình
settings-ai-models-none = Dịch vụ này không có mô hình nào.
settings-ai-models-none-local = Chưa có mô hình nào. Hãy tải một mô hình, rồi nhấn Làm mới.
settings-ai-models-no-runtime = Không có gì đang chạy. Hãy mở Ollama hoặc LM Studio, rồi nhấn Làm mới.
settings-ai-models-no-key = Hãy lưu khoá API trước.
settings-ai-models-refused = Khoá bị từ chối.
settings-ai-refresh = Làm mới
settings-ai-limit = Giới hạn độ dài câu trả lời
settings-ai-limit-detail = Lượng tối đa mô hình được viết cho một câu trả lời, tính bằng token, gồm cả phần suy nghĩ. Hãy tăng lên nếu câu trả lời bị ngắt giữa chừng.
settings-ai-cli-program = Chương trình
settings-ai-cli-missing = Không tìm thấy. Hãy cài đặt và đăng nhập, rồi mở lại trang này.
settings-ai-cli-model-detail = Mặc định là mô hình do Claude Code chọn. Các lựa chọn khác luôn là bản mới nhất của loại đó.
settings-ai-codex-model-detail = Mô hình do Codex chọn cho bạn.
settings-ai-claude-code-note = Chạy qua Claude Code của chính bạn, theo gói Claude của bạn và điều khoản của Anthropic. HiTechCloud Mail không bao giờ đọc thông tin đăng nhập của bạn và không cho nó dùng công cụ nào.
settings-ai-codex-note = Chạy qua Codex của chính bạn, theo gói ChatGPT hoặc khoá của bạn và điều khoản của OpenAI. HiTechCloud Mail không bao giờ đọc thông tin đăng nhập của bạn và sẽ dừng Codex nếu nó thử dùng công cụ.
settings-ai-gemini-note = Lấy khoá trong Google AI Studio, từ một dự án Cloud đã bật thanh toán. Ở bậc miễn phí của Google, nội dung bạn gửi có thể được dùng để cải thiện sản phẩm của Google và được người đánh giá của họ đọc.
settings-ai-antigravity-model-detail = Các mô hình Antigravity cho bạn dùng. Mặc định là mô hình do Antigravity chọn.
settings-ai-antigravity-note = Chạy qua Antigravity của chính bạn, theo tài khoản Google hoặc khoá của bạn và điều khoản của Google. HiTechCloud Mail không bao giờ đọc thông tin đăng nhập của bạn và sẽ dừng Antigravity nếu nó thử dùng công cụ. Cần phiên bản 1.5.1 trở lên.
settings-ai-try = Dùng thử
settings-ai-try-detail = Sửa một câu ngắn để kiểm tra xem mô hình có trả lời không.
settings-ai-try-button = Thử
settings-ai-try-running = Đang hỏi…
# { $answer }: the model's answer.
settings-ai-try-worked = Đã hoạt động: “{ $answer }”
settings-ai-facts = Cách hoạt động
settings-ai-fact-server = HiTechCloud Mail không có dịch vụ AI hay máy chủ trung gian nào: ứng dụng kết nối thẳng với nhà cung cấp bạn chọn, bằng khoá hoặc tài khoản của chính bạn.
settings-ai-fact-review = Mô hình không tự gửi, chuyển hay thay đổi gì cả. Bạn luôn xem câu trả lời trước rồi chọn phần muốn giữ.
settings-ai-fact-tools = Mô hình chỉ nhận phần văn bản bạn hỏi, hoặc những thư HiTechCloud Mail tìm được để trả lời câu hỏi, ngoài ra không có gì khác: không công cụ, không tệp.

## The reader's card

ai-card-summary = Tóm tắt
# { $language }: the language's own name, "Deutsch".
ai-card-translation = Bản dịch · { $language }
ai-card-thinking = Đang suy nghĩ…
# After the model's name, on an answer written like the user's own emails ("Haiku · like 8 of your emails").
ai-card-voice = { $count ->
   *[other] giống { $count } thư của bạn
}
ai-card-copy = Sao chép
ai-card-again = Thử lại
ai-card-close = Đóng
ai-card-open-settings = Mở Cài đặt
# { $provider }: a company ("Anthropic") or a service's address.
ai-card-notice = Cuộc trò chuyện này sẽ được gửi đến { $provider } theo điều khoản của họ. Bạn chỉ được hỏi một lần.
ai-card-continue = Tiếp tục
ai-card-cancel = Huỷ
ai-menu-summarize = Tóm tắt
ai-menu-translate = Dịch thư
ai-menu-translate-to = Dịch sang…
ai-language-search = Tìm ngôn ngữ
# The last row of the list of languages while the search names none of them:
# { $language } is what was typed, used as the language.
ai-menu-translate-typed = Dịch sang “{ $language }”
ai-review-go = Thực hiện

## The composer's writing help: ⌘J's menu and the card above the message

ai-compose-tip = Trợ giúp viết
ai-menu-write = Viết…
ai-menu-tone = Đổi giọng văn…
ai-menu-ask = Thay đổi…
ai-menu-back = Quay lại
ai-action-write = Viết
ai-action-reply = Trả lời
ai-action-improve = Viết hay hơn
ai-action-fix-grammar = Sửa ngữ pháp
ai-action-shorten = Rút ngắn
ai-action-expand = Viết dài hơn
ai-action-ask = Thay đổi
ai-tone-friendlier = Thân thiện hơn
ai-tone-more-formal = Trang trọng hơn
ai-tone-more-direct = Thẳng thắn hơn
ai-tone-more-confident = Tự tin hơn
ai-card-title = Trợ giúp viết
ai-ask-write = Bạn muốn viết gì?
ai-ask-ask = Bạn muốn sửa gì?
# { $provider }: a company ("Anthropic") or a service's address.
ai-review-notice = Nội dung bạn viết và cuộc trò chuyện bạn đang trả lời sẽ được gửi đến { $provider } theo điều khoản của họ. Bạn chỉ được hỏi một lần.
# The same, with Settings › AI › Write like me on.
ai-review-notice-voice = Nội dung bạn viết, cuộc trò chuyện bạn đang trả lời và tối đa 10 thư bạn đã gửi trước đây, làm mẫu cho văn phong của bạn, sẽ được gửi đến { $provider } theo điều khoản của họ. Bạn chỉ được hỏi một lần.
ai-review-nothing = Hãy viết gì đó trước, hoặc chọn đoạn cần sửa.
ai-review-replace = Thay thế
ai-review-insert = Chèn
ai-review-apply-tip = Đưa vào thư
ai-review-stop = Dừng
ai-review-discard = Bỏ

## Fix grammar, in the message itself: the bar over it, and each correction's own box

ai-fix-word = Một chỗ sửa
ai-fix-working = Đang sửa…
ai-fix-previous = Chỗ sửa trước
ai-fix-next = Chỗ sửa tiếp theo
ai-fix-original = Bản gốc
ai-fix-reject = Từ chối
ai-fix-accept = Chấp nhận
ai-fix-accepted = Đã chấp nhận các chỗ sửa
ai-fix-rejected = Đã khôi phục văn bản của bạn
ai-fix-none = Không tìm thấy lỗi nào
ai-fix-put-back = Khôi phục
ai-fix-correct = Sửa
ai-fix-count = { $count ->
    *[other] { $count } chỗ sửa
}

# The same, once writing help changed the message any other way (shorter, as asked, translated)
ai-edit-word = Một thay đổi
ai-edit-previous = Thay đổi trước
ai-edit-next = Thay đổi tiếp theo
ai-edit-accepted = Đã chấp nhận các thay đổi
ai-edit-none = Không có gì để thay đổi
ai-edit-count = { $count ->
    *[other] { $count } thay đổi
}

## What went wrong (`AiError`)

ai-error-not-set-up = Trợ giúp viết chưa được thiết lập: hãy chọn nhà cung cấp và mô hình trong Cài đặt › AI.
ai-error-bad-endpoint = Không dùng được địa chỉ đó. Hãy dùng https://, hoặc http:// nếu chỉ nằm trên { -device } này.
ai-error-unreachable = Không có phản hồi. Mô hình có đang chạy không, và bạn có kết nối mạng không?
ai-error-unauthorized = Khoá hoặc thông tin đăng nhập bị từ chối.
ai-error-rate-limited = Nhà cung cấp đang bận hoặc gói của bạn đã hết hạn mức. Hãy thử lại sau.
ai-error-no-such-model = Mô hình đó hiện không dùng được. Hãy chọn mô hình khác trong Cài đặt › AI.
ai-error-too-long = Nội dung quá dài so với mô hình này.
ai-error-provider = Lần này nhà cung cấp không trả lời được.
ai-error-bad-answer = Không đọc được câu trả lời.
ai-error-cli-missing = Không tìm thấy chương trình ở những nơi HiTechCloud Mail tìm.
ai-error-cli-signed-out = Chương trình chưa đăng nhập. Hãy mở nó trong cửa sổ dòng lệnh và đăng nhập trước.
ai-error-tool-refused = Mô hình đã thử dùng công cụ nên HiTechCloud Mail đã dừng lại.
ai-error-cli-outdated = Phiên bản này quá cũ so với HiTechCloud Mail. Hãy cập nhật rồi thử lại.
ai-error-cli-extras = Chương trình có thiết lập hook hoặc máy chủ MCP, có thể chạy trước khi HiTechCloud Mail kịp dừng chúng. Hãy gỡ chúng, hoặc chọn nhà cung cấp khác.
ai-error-timed-out = Đã hết thời gian chờ câu trả lời.
ai-error-cancelled = Đã dừng.

## An answer stopped at the limit (Settings › AI) before it was finished

# { $limit }: the limit in tokens, its thousands grouped ("10,000"); always a round number of thousands.
ai-limit-reached = Câu trả lời đã chạm giới hạn { $limit } token và dừng trước khi hoàn tất.
ai-limit-change = Đổi giới hạn

## The panel beside the mail (ask_panel.rs)

ask-title = Hỏi
ask-placeholder = Tìm thư, đặt câu hỏi…
# The field once something was asked: a correction ("no, the whole year") or another question.
ask-placeholder-next = Nói thêm, hoặc hỏi điều khác…
# Over questions about the email that is open. { $subject }: its subject.
ask-about-open = Về “{ $subject }”
# Over questions about every email.
ask-about-all = Trong toàn bộ thư của bạn
ask-new = Cuộc trò chuyện mới
ask-send = Hỏi
ask-stopped = Đã dừng.
ask-suggest-find = Tìm hoá đơn tháng trước
ask-suggest-week = Tuần này có thư gì quan trọng?
ask-suggest-todo = Tôi cần làm những gì?
ask-suggest-reply = Soạn thư trả lời
ask-needs-model = Hãy chọn mô hình trả lời trong Cài đặt › AI.
# { $provider }: a company ("Anthropic") or a service's address.
ask-notice = Câu hỏi của bạn sẽ được gửi đến { $provider } theo điều khoản của họ. Nếu cần đọc thư để trả lời, các thư đó cũng sẽ được gửi đến đó. Bạn chỉ được hỏi một lần.
ask-replying = Thư trả lời đã mở và có sẵn nội dung đề xuất: hãy đọc lại trước khi gửi.
ask-reply-busy = Hãy hoàn tất hoặc đóng thư bạn đang viết trước.
# The model's answer could not be used.
ask-unclear = Mô hình không hiểu. Hãy thử lại, hoặc nói theo cách khác.
ask-looking = Đang tìm…
ask-found = { $n ->
   *[other] Đã tìm thấy { $count } thư, hiện trong danh sách.
}
ask-found-about = Đã tìm thấy khoảng { $count } thư, hiện trong danh sách.
ask-found-none = Không tìm thấy thư nào.
ask-wider-dates = Tìm ở mọi thời điểm
ask-wider-words = Tìm mà bỏ qua các từ này
ask-read = { $count ->
    [0] AI chưa đọc thư nào
   *[other] AI đã đọc { $count } thư
}
# When not all that was found was read. { $found }: how many were found.
ask-read-of = AI đã đọc { $count } trong số { $found } thư tìm thấy
# { $found }: how many were counted, and there are more.
ask-read-of-more = AI đã đọc { $count } trong số hơn { $found } thư tìm thấy
# A button: has the AI read { $count } more of the emails found, and answer again.
ask-read-more = Đọc thêm { $count } thư
# A button: opens a reply to { $name }, who wrote the email the answer comes from.
ask-reply-to = Trả lời { $name }
# { $provider }: the company whose model was asked, such as Anthropic.
ask-sealed = { $count ->
   *[other] Có { $count } thư tìm thấy đã được mã hoá nên không được gửi đến { $provider }. Câu trả lời có thể chưa đầy đủ.
}
# { $what }: what was looked for, as the ask-with- messages say it: "from Orange, “invoice”".
ask-step-searched = Tìm: { $what }
ask-step-read = Đang đọc “{ $subject }”
ask-with-word = “{ $word }”
ask-with-from = từ { $who }
ask-with-to = gửi đến { $who }
ask-with-person = trao đổi với { $who }
ask-with-subject = tiêu đề “{ $word }”
ask-with-attachment = có tệp đính kèm
ask-with-since = từ ngày { $day }
ask-with-before = trước ngày { $day }
ask-with-not = trừ thư { $what }
ask-with-or = hoặc
