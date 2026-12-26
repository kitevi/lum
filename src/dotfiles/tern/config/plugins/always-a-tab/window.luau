-- Tern leaves the window empty when its last tab closes, and has no setting
-- for it. This opens a new tab instead.

-- When it last did. A shell that ends as it starts (an `exit` in its startup
-- file) closes its tab at once, and would be started again without end.
local opened = -math.huge

local function ensure(cx)
	if #cx.session:tabs() == 0 and tern.now() - opened > 1000 then
		opened = tern.now()
		cx.layout:new_tab()
	end
end

tern.on("tab_closed", function(_ev, cx)
	ensure(cx)
end)
