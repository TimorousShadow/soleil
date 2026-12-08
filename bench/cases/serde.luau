local serde = require("@lune/serde")

local rows = table.create(20000)
for i = 1, 20000 do
	rows[i] = {
		id = i,
		name = "player" .. i,
		coins = i * 3,
		tags = { "a", "b", tostring(i % 7) },
		active = i % 2 == 0,
	}
end

local size = 0
for _ = 1, 10 do
	local json = serde.encode("json", rows)
	local back = serde.decode("json", json)
	size += #json + #back
end

local blob = string.rep("groundwork ", 400000)
for _ = 1, 10 do
	local packed = serde.compress("zstd", blob)
	size += #serde.decompress("zstd", packed)
	size += #serde.hash("blake3", blob)
end
print(size)
