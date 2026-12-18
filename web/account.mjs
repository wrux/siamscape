const cover = document.querySelector('#loading');
const panel = document.querySelector('#account');
const menu = document.querySelector('#leave');
const params = new URLSearchParams(location.search);
// The website's play page opens /game?play=<character> in a frame. Its sign-in and
// account pages own those flows, so leaving sends the whole tab back to the site.
const launched = params.get('play');

export function leave(sitePath) {
  if (!launched) return location.replace('/game');
  (window.top || window).location.assign(sitePath);
}

async function request(path, data = {}) {
  const response = await fetch('/api/' + path, {
    method:'POST', headers:{'Content-Type':'application/json'}, body:JSON.stringify(data),
    signal:AbortSignal.timeout(12000), cache:'no-store',
  });
  if (response.status === 503) {
    const error = await response.json().catch(() => null);
    throw Error(error?.message || 'Account service unavailable. Please try again.');
  }
  if (response.status >= 500) throw Error('Account service unavailable. Please try again.');
  const result = await response.json();
  if (!response.ok) throw Error(result.message || 'Please check your details and try again.');
  return result;
}

export async function chooseCharacter() {
  const session = await request('session');
  if (session.local) return {name:params.get('name') || 'Wayfarer', local:true};
  if (launched) {
    if (session.username) return {name:launched, username:session.username};
    leave('/signin');
    return new Promise(() => {});
  }
  cover.classList.add('gate');
  panel.hidden = false;
  return new Promise((resolve,reject) => {
    function play({name,username}) {
      panel.replaceChildren();
      panel.hidden=true;
      cover.classList.remove('gate');
      resolve({name,username});
    }
    function show(title, content) {
      // Only static templates go into the panel. All account data uses textContent.
      panel.innerHTML = '<h2></h2>'+content+'<p role="alert"></p>';
      panel.querySelector('h2').textContent=title;
      panel.scrollTop=0;
      panel.querySelector('input:not([type=hidden]),button')?.focus({preventScroll:true});
    }
    function bind(selector, action) {
      const node=panel.querySelector(selector);
      if(!node) return;
      node.addEventListener(node.tagName==='FORM'?'submit':'click',async event=>{
        event.preventDefault();
        if(panel.inert) return;
        panel.inert=true;
        try { await action(node); }
        catch(e) { panel.querySelector('[role=alert]').textContent=e.message; }
        finally { panel.inert=false; }
      });
    }
    const link=(id,text)=>'<button type="button" class="link" id="'+id+'">'+text+'</button>';
    function credentials(mode) {
      const register=mode==='register', recover=mode==='recover', change=mode==='password', login=mode==='login';
      const title={login:'Sign in',register:'Create account',recover:'Reset password',password:'Change password'}[mode];
      const guest=register && session.characters.length>0;
      show(title,`<form>
        ${change?'':'<label>Account name<input required autocomplete="username" name="username" minlength="3" maxlength="24" pattern="[a-zA-Z0-9_\\-]{3,24}" autocapitalize="none" spellcheck="false"></label>'}
        ${register?'<small>Use 3–24 letters, numbers, underscores or hyphens. Your character name is separate.</small>':''}
        ${recover?'<label>Recovery code<input name="recovery" required autocomplete="off" spellcheck="false"></label>':''}
        ${change?'<label>Current password<input name="current_password" type="password" required autocomplete="current-password"></label>':''}
        <label>${login || register?'Password':'New password'}<input name="password" type="password" minlength="15" maxlength="128" autocomplete="${login?'current-password':'new-password'}" required></label>
        ${login?'':'<small>Use at least 15 characters.</small><label>Confirm password<input type="password" name="confirm" required autocomplete="new-password"></label>'}
        ${guest?'<label><input type="checkbox" name="import">Bring my guest characters into this account</label><small id="legacy"></small>':''}
        <button class="primary">${title}</button>
      </form><div class="links">${login?link('create','Create account')+link('recover','Forgot password?'):link('back',change?'Back to characters':'Back to sign in')}</div>`);
      if(login && session.test_available) {
        panel.querySelector('form').insertAdjacentHTML('afterend',`
          <button type="button" id="demo">
            <img src="/assets/ui/pack.png" alt="" width="34" height="34">
            <span>${session.test_saved
              ? 'Resume test account<small>Mali Test · Continue with your saved progress</small>'
              : 'Play test account<small>16 item types · 21 trained skills · 2,500 baht</small>'}</span>
          </button>`);
        bind('#demo',async()=>play(await request('demo')));
      }
      if(guest) panel.querySelector('#legacy').textContent=session.characters.map(c=>c.name).join(', ');
      bind('#create',()=>credentials('register'));
      bind('#recover',()=>credentials('recover'));
      bind('#back',()=>change?roster():credentials('login'));
      bind('form',async form=>{
        const data=Object.fromEntries(new FormData(form));
        if(!login && data.password!==data.confirm) throw Error('Passwords do not match.');
        delete data.confirm;
        if(register) data.import=!!data.import;
        const result=await request(mode,data);
        form.reset();
        if(!result.recovery) return roster();
        show('Save your recovery code',`<p>Keep this code in a safe place. It is shown only once and lets you reset your password. Any previous code has expired.</p>
          <code></code><button id="saved" class="primary">I’ve saved my code</button>`);
        panel.querySelector('code').textContent=result.recovery;
        bind('#saved',()=>roster());
      });
    }
    async function roster(profile) {
      profile ??= await request('session');
      if (!profile.username) return credentials('login');
      const enter=name=>play({name,username:profile.username});
      show('Choose a character',`<small id="identity"></small>
        <div class="roster"></div>
        <form><label>New character name<input name="hero" required maxlength="24" autocomplete="off" spellcheck="false"></label>
          <button class="primary">Create and play</button></form>
        <div class="links">${link('change','Change password')}${link('signout','Sign out')}</div>`);
      panel.querySelector('#identity').textContent='Signed in as '+profile.username;
      if (profile.demo) {
        panel.querySelector('#identity').textContent='Test account · Saved in this browser';
        panel.querySelector('form').remove();
        panel.querySelector('#change').remove();
      }
      const list=panel.querySelector('.roster');
      for(const hero of profile.characters) {
        const button=document.createElement('button');
        button.className='hero';
        button.innerHTML='<div><span></span><small></small></div>Play ›';
        button.querySelector('span').textContent=hero.name;
        button.querySelector('small').textContent=hero.last_x==null?'New journey':'Saved '+hero.updated_at+' UTC';
        button.onclick=()=>enter(hero.name);
        list.append(button);
      }
      const input=panel.querySelector('[name=hero]');
      if(input) input.value=params.get('name') || (profile.characters.length?'':'Wayfarer');
      bind('form',form=>{
        const name=form.elements.hero.value.trim();
        if (!/^[\p{L}\p{M}0-9 _-]{1,24}$/u.test(name)) throw Error('Use letters, numbers, spaces, underscores or hyphens.');
        if (profile.characters.some(c=>c.name.toLowerCase()===name.toLowerCase())) throw Error('Choose Play above to resume that character.');
        enter(name);
      });
      bind('#change',()=>credentials('password'));
      bind('#signout',async()=>{await request('logout');leave('/');});
    }
    if(session.username) roster(session).catch(reject);
    else credentials('login');
  });
}

export function inGame(stop) {
  menu.hidden=false;
  const toggle=menu.querySelector('button'), actions=menu.querySelector('div');
  for(const event of ['pointerdown','pointerup','mousedown','mouseup','keydown','keyup','wheel']) {
    menu.addEventListener(event,e=>e.stopPropagation());
  }
  toggle.hidden=!stop;
  if(!stop) return;
  toggle.onclick=()=>{
    actions.hidden=!actions.hidden;
    toggle.setAttribute('aria-expanded',String(!actions.hidden));
    if(actions.hidden) document.querySelector('canvas').focus();
  };
  menu.querySelector('#switch').onclick=()=>{stop();leave('/account');};
  menu.querySelector('#logout').onclick=async()=>{
    stop();
    try {await request('logout'); leave('/');}
    catch {menu.querySelector('span').textContent='Sign out failed. Retry.';}
  };
}
