import assert from 'node:assert/strict';
import { randomBytes } from 'node:crypto';

export const credentials = () => ({
  username:'test_'+randomBytes(8).toString('hex'), password:randomBytes(22).toString('hex')
});

export async function api(origin, action, body={}, cookie='', expected=200) {
  const response = await fetch(origin+'/api/'+action, {method:'POST',
    headers:{origin,cookie,'content-type':'application/json'},body:JSON.stringify(body)});
  const data = await response.json();
  assert.equal(response.status,expected,action+' '+response.status+' '+(data.message||''));
  const header=response.headers.get('set-cookie');
  if(header){
    assert.match(header,/HttpOnly/i);
    assert.match(header,/SameSite=Strict/i);
    cookie=header.split(';')[0];
  }
  return {...data,cookie};
}

export async function ticketFor(origin,name,cookie) {
  let username;
  if (!cookie) {
    const user=credentials();
    username=user.username;
    cookie=(await api(origin,'register',user)).cookie;
  } else {
    username=(await api(origin,'session',{},cookie)).username;
  }
  return api(origin,'ticket',{name,username},cookie);
}
