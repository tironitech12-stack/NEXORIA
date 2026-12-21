# Aplica o remendo do servidor (ver delta.rs): [v] troca, [] apaga, {chave: remendo} desce.
# Só copia o que mudou; o resto, como o mapa parado, continua sendo a mesma referência.
static func apply(old,patch):
	if patch is Array:return patch[0]
	if patch.is_empty():return old
	var out=old.duplicate()
	for key in patch:
		var change=patch[key]
		if out is Array:
			var i=int(key)
			if i>=out.size():out.resize(i+1)
			out[i]=apply(out[i],change)
		elif change is Array and change.is_empty():out.erase(key)
		else:out[key]=apply(out.get(key),change)
	return out
