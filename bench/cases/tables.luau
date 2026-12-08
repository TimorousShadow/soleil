local count = 0
for round = 1, 20 do
	local items = table.create(100000)
	for i = 1, 100000 do
		items[i] = { id = (i * 7919 + round) % 100003, name = "item" .. i }
	end
	table.sort(items, function(a, b)
		return a.id < b.id
	end)
	local index = {}
	for _, item in items do
		index[item.name] = item.id
	end
	count += #items + (index["item500"] or 0)
end
print(count)
