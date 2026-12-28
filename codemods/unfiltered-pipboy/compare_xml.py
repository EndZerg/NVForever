"""Conservative resolved XML comparison; never writes game files."""
import argparse
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
from validate_xml import check, CONTRACTS

GEOMETRY = {'x', 'y', 'width', 'height'}
LITERAL = re.compile(r'[+-]?(?:\d+(?:\.\d*)?|\.\d+)')

def parse(source):
    if re.search(r'<!\s*(DOCTYPE|ENTITY)', source, re.I):
        raise ValueError('DTD/entity declaration')
    source = re.sub(r'&([A-Za-z_][\w.-]*);', lambda m: m[0] if m[1] in {'amp','lt','gt','apos','quot'} else '&amp;'+m[1]+';', source)
    source = re.sub(r'^\s*<\?xml[^?]*\?>', '', source, count=1)
    root = ET.fromstring('<audit_root>'+source+'</audit_root>')
    if any(e.tag.lower().split('}')[-1]=='include' for e in root.iter()):
        raise ValueError('unresolved includes')
    return root

def compare(kind, baseline, candidate):
    for name, source in [('baseline',baseline),('candidate',candidate)]:
        result=check(kind,source)
        if result['status']!='subset-present':
            return {'status':'blocked','reason':name+' '+str(result)}
    try: a,b=parse(baseline),parse(candidate)
    except (ValueError,ET.ParseError) as exc: return {'status':'blocked','reason':str(exc)}
    changes=[]
    def walk(a,b,path):
        if a.tag!=b.tag or a.attrib!=b.attrib or len(a)!=len(b):
            raise ValueError('structure/attributes changed: '+path)
        av,bv=(a.text or '').strip(),(b.text or '').strip()
        if (a.tail or '').strip()!=(b.tail or '').strip():
            raise ValueError('tail changed: '+path)
        if av!=bv:
            if a.tag.lower() not in GEOMETRY or len(a) or not LITERAL.fullmatch(av) or not LITERAL.fullmatch(bv):
                raise ValueError('nonliteral geometry or protected trait changed: '+path)
            changes.append((path,av,bv))
        for i,(left,right) in enumerate(zip(a,b)):
            walk(left,right,path+'/'+left.tag+'['+str(i)+']')
    try: walk(a,b,'root')
    except ValueError as exc: return {'status':'blocked','reason':str(exc)}
    return {'status':'geometry-only','changes':changes}

def main():
    p=argparse.ArgumentParser(description=__doc__); p.add_argument('kind',choices=CONTRACTS); p.add_argument('baseline',type=Path); p.add_argument('candidate',type=Path); a=p.parse_args()
    try: result=compare(a.kind,a.baseline.read_text(encoding='utf-8-sig'),a.candidate.read_text(encoding='utf-8-sig'))
    except (OSError,UnicodeError) as exc: result={'status':'blocked','reason':str(exc)}
    print(result); return 0 if result['status']=='geometry-only' else 1
if __name__=='__main__': sys.exit(main())
