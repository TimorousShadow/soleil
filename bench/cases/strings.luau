local total = 0
for round = 1, 30 do
	local parts = table.create(20000)
	for i = 1, 20000 do
		parts[i] = string.format("%d:%s:%.2f", i, string.rep("x", i % 16), i / 3)
	end
	local joined = table.concat(parts, ",")
	local replaced = string.gsub(joined, "x+", "y")
	for word in string.gmatch(replaced, "[^,]+") do
		total += #word
	end
	total += #string.upper(joined) + round
end
print(total)
