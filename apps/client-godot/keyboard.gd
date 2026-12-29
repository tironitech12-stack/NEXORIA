extends Node
# Teclado no navegador do celular. O teclado só abre quando um campo HTML recebe foco dentro do
# próprio toque; o teclado virtual do Godot perde o foco para a camada de IME, que o retoma a cada
# 100 ms. Por isso o toque num LineEdit ou TextEdit abre aqui uma barra HTML no alto da tela: o que
# se digita vai para o campo do jogo, e a barra nunca fica atrás do teclado.
var touch
var field
var callbacks=[]

const PAGE="""
(function(){
	if(window.nexoriaKb)return;
	var bar=document.createElement('div');
	bar.id='nexoria-kb';
	bar.style.cssText='position:fixed;left:0;right:0;top:0;z-index:100;display:none;box-sizing:border-box;padding:8px;padding-top:calc(8px + env(safe-area-inset-top));padding-left:calc(8px + env(safe-area-inset-left));padding-right:calc(8px + env(safe-area-inset-right));background:#102622;border-bottom:3px solid #ffcf79;font:16px sans-serif;color:#fff1d0;touch-action:manipulation';
	var label=document.createElement('div');
	label.style.cssText='margin:0 0 6px;font-size:14px;color:#ffcf79;white-space:nowrap;overflow:hidden;text-overflow:ellipsis';
	var row=document.createElement('div');
	row.style.cssText='display:flex;gap:8px;align-items:stretch';
	bar.appendChild(label);
	bar.appendChild(row);
	document.body.appendChild(bar);
	var ime=document.querySelector('div.ime');
	var canvas=document.getElementById('canvas');
	var input=null,start=null,swallow=false,leaving=0;
	var kb=window.nexoriaKb={active:false};
	function button(text,fn){
		var b=document.createElement('button');
		b.type='button';
		b.textContent=text;
		b.style.cssText='flex:none;min-width:64px;min-height:48px;padding:0 14px;border:2px solid #ebbd77;border-radius:6px;background:#ffcb76;color:#182c26;font:bold 16px sans-serif';
		b.addEventListener('mousedown',function(e){e.preventDefault()});
		b.addEventListener('click',fn);
		return b;
	}
	function finish(send){
		if(!kb.active)return;
		kb.active=false;
		clearTimeout(leaving);
		var value=input.value,old=input;
		input=null;
		bar.style.display='none';
		old.blur();
		row.textContent='';
		if(canvas)canvas.focus();
		if(send)kb.submit(value);else kb.close(value);
	}
	function follow(){
		var v=window.visualViewport;
		bar.style.top=(v?v.offsetTop:0)+'px';
	}
	if(window.visualViewport){
		window.visualViewport.addEventListener('resize',follow);
		window.visualViewport.addEventListener('scroll',follow);
	}
	kb.hide=function(){finish(false)};
	kb.open=function(s){
		if(kb.active)finish(false);
		input=document.createElement(s.lines?'textarea':'input');
		if(s.lines)input.rows=window.innerHeight<500?2:4;else input.type=s.secret?'password':'text';
		if(s.max>0)input.maxLength=s.max;
		input.value=s.text;
		input.placeholder=s.hint;
		input.autocomplete='off';
		input.setAttribute('aria-label',s.hint||'Texto');
		input.enterKeyHint=s.send?'send':'done';
		input.style.cssText='flex:1;min-width:0;min-height:48px;box-sizing:border-box;padding:8px 10px;border:2px solid #8a5a2b;border-radius:6px;background:#3a2a1c;color:#fff1d0;font:17px sans-serif;outline:none;resize:none';
		input.addEventListener('input',function(){kb.input(input.value)});
		input.addEventListener('keydown',function(e){
			e.stopPropagation();
			if(e.key==='Enter'&&!s.lines&&!e.isComposing){e.preventDefault();finish(true)}
			if(e.key==='Escape')finish(false);
		});
		input.addEventListener('keyup',function(e){e.stopPropagation()});
		var me=input;
		input.addEventListener('blur',function(){
			leaving=setTimeout(function(){if(input===me&&document.activeElement!==me)finish(false)},250);
		});
		label.textContent=s.hint;
		row.textContent='';
		row.appendChild(input);
		row.appendChild(button(s.send?'Enviar':'OK',function(){finish(!s.lines)}));
		kb.active=true;
		bar.style.display='block';
		follow();
		input.focus();
		try{input.setSelectionRange(input.value.length,input.value.length)}catch(e){}
	};
	// A camada de IME e o canvas não podem tirar o foco do campo enquanto se digita.
	if(ime)ime.focus=function(){};
	if(canvas){
		var take=canvas.focus;
		canvas.focus=function(){if(!kb.active)take.apply(this,arguments)};
	}
	window.addEventListener('touchstart',function(e){
		if(bar.contains(e.target))return;
		if(kb.active){
			// Tocar fora só fecha o teclado: o toque não chega ao mapa nem aos botões.
			finish(false);
			swallow=true;
			e.preventDefault();
			e.stopPropagation();
			return;
		}
		var t=e.changedTouches[0];
		start=e.touches.length===1?{x:t.clientX,y:t.clientY,id:t.identifier}:null;
	},{capture:true,passive:false});
	window.addEventListener('touchmove',function(e){
		if(swallow){e.stopPropagation();if(e.cancelable)e.preventDefault()}
	},{capture:true,passive:false});
	function end(e){
		if(bar.contains(e.target))return;
		if(swallow){
			if(e.touches.length===0)swallow=false;
			e.stopPropagation();
			if(e.cancelable)e.preventDefault();
			return;
		}
		var t=e.changedTouches[0],from=start;
		start=null;
		if(e.type!=='touchend'||!from||from.id!==t.identifier||e.target!==canvas)return;
		if(Math.abs(t.clientX-from.x)>12||Math.abs(t.clientY-from.y)>12)return;
		var r=canvas.getBoundingClientRect();
		kb.tap((t.clientX-r.left)/r.width,(t.clientY-r.top)/r.height);
	}
	window.addEventListener('touchend',end,{capture:true,passive:false});
	window.addEventListener('touchcancel',end,{capture:true,passive:false});
})();
"""

func setup(layer):
	touch=layer
	name="Keyboard"
	if not OS.has_feature("web"):return
	JavaScriptBridge.eval(PAGE,true)
	var page=JavaScriptBridge.get_interface("nexoriaKb")
	# As funções chamadas pela página rodam na hora: o foco ainda conta como parte do toque.
	for fn in [on_tap,on_input,on_submit,on_close]:callbacks.append(JavaScriptBridge.create_callback(fn))
	# Atribuição de propriedade: num objeto do JavaScript, set() chamaria um método da página.
	page.tap=callbacks[0]
	page.input=callbacks[1]
	page.submit=callbacks[2]
	page.close=callbacks[3]

# Campo de texto sob o ponto (em unidades do viewport), na janela da frente ou na tela.
func field_at(at):
	var win=touch.top_window()
	var node=touch.under(win,at-Vector2(win.position)) if win!=null else touch.under(get_tree().root,at)
	if node is LineEdit or node is TextEdit:
		return node if node.editable else null
	return null

# O que a barra precisa saber sobre o campo.
func spec(node):
	var one=node is LineEdit
	return {
		"text":node.text,
		"hint":node.placeholder_text,
		"max":node.max_length if one else 0,
		"secret":one and node.secret,
		"lines":not one,
		"send":one and touch.game.screen=="world" and is_instance_valid(touch.game.entry) and node==touch.game.entry}

func on_tap(args):
	var at=Vector2(float(args[0]),float(args[1]))*get_tree().root.get_visible_rect().size
	var node=field_at(at)
	if node==null:return
	field=node
	JavaScriptBridge.eval("window.nexoriaKb.open(%s)"%JSON.stringify(spec(node)),true)

# Escreve no campo como se a pessoa tivesse digitado nele.
func write(value):
	if not is_instance_valid(field) or field.text==value:return
	field.text=value
	if field is LineEdit:
		field.caret_column=field.text.length()
		field.text_changed.emit(field.text)
	else:
		field.text_changed.emit()

func on_input(args):
	write(str(args[0]))

func on_submit(args):
	write(str(args[0]))
	var node=field
	drop()
	if is_instance_valid(node) and node is LineEdit:node.text_submitted.emit(node.text)

func on_close(args):
	write(str(args[0]))
	drop()

func drop():
	if is_instance_valid(field):field.release_focus()
	field=null

func _process(_dt):
	# O campo sumiu (painel fechado, tela trocada): a barra vai junto.
	if field!=null and (not is_instance_valid(field) or not field.is_visible_in_tree()):
		field=null
		if OS.has_feature("web"):JavaScriptBridge.eval("window.nexoriaKb.hide()",true)
