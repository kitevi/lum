-- Tern splits a terminal pane and opens a file block when a file is dropped
-- on any of its edges; only the middle 32% inserts the path into the app.
-- Claim those drop opens and type the path into the focused terminal instead.

-- Hide the split-side landing preview for file drags (Tern adds tn-dragging
-- only while dragging a pane). The center .swap preview stays.
tern.css("hide-file-split-preview", [[
	html:not(.tn-dragging) .tn-drop:not(.swap) {
		display: none !important;
	}
]])

tern.route.open(function(req, cx)
	if req.origin ~= "drop" or req.how ~= "split" then
		return nil
	end
	-- Typed at a prompt, a control character in the name can run a command.
	if string.find(req.path, "%c") then
		return nil
	end
	local local_host = nil
	for _, host in cx.hosts:list() do
		if host.kind == "local" and host.name == req.host then
			local_host = host
			break
		end
	end
	if local_host == nil then
		return nil
	end
	local pane = cx.session:focused()
	if pane == nil then
		return nil
	end
	local info = cx.session:pane(pane)
	if info == nil or info.kind ~= "terminal" then
		return nil
	end
	-- A drop on an edge has no pane id in its request, so only claim it when
	-- the focused terminal is the tab's only pane: then it must be the target.
	local tab = cx.session:tab_of(pane)
	local layout = tab ~= nil and cx.session:layout(tab) or nil
	if layout == nil or layout.root.pane ~= pane or #layout.floats > 0 then
		return nil
	end
	cx.hosts:send(local_host.id, {
		op = "insert",
		pane = pane,
		cwd = info.cwd or "",
		path = req.path,
	}):next(function() end)
	return { handled = true }
end)
