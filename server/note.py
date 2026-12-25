# makes notes like GitHub's, signed with a throwaway key, for trying out publishing. Used by server/test.py and art/update.py
_js="""const c=require('crypto'),fs=require('fs'),[,D,n,ch]=process.argv,b=(o)=>Buffer.from(JSON.stringify(o)).toString('base64url');let k;
if(fs.existsSync(D+'/key.pem'))k=c.createPrivateKey(fs.readFileSync(D+'/key.pem'));else{const p=c.generateKeyPairSync('rsa',{modulusLength:2048});k=p.privateKey;fs.writeFileSync(D+'/key.pem',k.export({type:'pkcs8',format:'pem'}));fs.writeFileSync(D+'/keys.json',JSON.stringify({keys:[{...p.publicKey.export({format:'jwk'}),kid:'t'}]}))}
const x=JSON.parse(ch),h=b({alg:'RS256',kid:'t'})+'.'+b({iss:'https://token.actions.githubusercontent.com',aud:'https://levi.samschneider.dev',exp:Date.now()/1000+300,repository:'Beasleydog/levi',ref:'refs/heads/release',workflow_ref:'Beasleydog/levi/.github/workflows/release.yml@refs/heads/release',run_number:n,sha:'abc',...x});
if(x.forge)k=c.generateKeyPairSync('rsa',{modulusLength:2048}).privateKey;process.stdout.write(h+'.'+c.sign('RSA-SHA256',Buffer.from(h),k).toString('base64url'))"""
def note(n,**ch): return subprocess.run(['node','-e',_js,D,str(n),json.dumps(ch)],capture_output=True,text=True,check=True).stdout
note(1)
