"""Read-only subset check for resolved NVForever 0.10.2 Pip-Boy XML.
Not a native parser or proof of engine compatibility. No game files are bundled.
"""
import argparse
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

CONTRACTS = {
    'stats': ('stats_special_container','stats_skills_container','stats_perks_container','stats_list_template','stats_effects_template','stats_tailline_status','stats_tailline_SPECIAL','stats_tailline_skills','stats_tailline_perks','stats_tailline_general'),
    'inventory': ('IM_InventoryListTemplate','IM_InventoryListTemplateRect','IM_Template_ItemMarker','TabButtonTemplate'),
    'map': ('MapMarkerTemplate','WorldMapQuestMarkerTemplate','LocalMapQuestMarkerTemplate','WaypointTemplate','PathLineTemplate','MM_LocalMap_ClipWindow','MM_LocalMap_ParentImage','MM_LocalMapCursor','MM_WaveformRect','MM_Waveform','MM_WaveformCenterLine','MM_ListMarkerTemplate','TabButtonTemplate'),
}

def check(kind, source):
    if re.search(r'<!\s*(DOCTYPE|ENTITY)',source,re.I):
        return {'status':'unresolved','reason':'DTD/entity declaration not accepted'}
    # Vanilla symbolic GMST entities are not standard XML entities. Mask them for
    # this structural check only, never modify the original or infer their value.
    source=re.sub(r'&([A-Za-z_][\w.-]*);',lambda m:m[0] if m[1] in {'amp','lt','gt','apos','quot'} else 'UNRESOLVED_ENTITY',source)
    source=re.sub(r'^\s*<\?xml[^?]*\?>','',source,count=1)
    try: root=ET.fromstring('<audit_root>'+source+'</audit_root>')
    except ET.ParseError as exc: return {'status':'unresolved','reason':str(exc)}
    if any(e.tag.lower().split('}')[-1]=='include' for e in root.iter()):
        return {'status':'unresolved','reason':'includes must first be expanded using the actual native source tree'}
    names={v.casefold() for e in root.iter() for k,v in e.attrib.items() if k.lower()=='name'}
    missing=[n for n in CONTRACTS[kind] if n.casefold() not in names]
    return {'status':'missing' if missing else 'subset-present','missing':missing}

def main():
    p=argparse.ArgumentParser(description=__doc__); p.add_argument('kind',choices=CONTRACTS); p.add_argument('file',type=Path); args=p.parse_args()
    try: result=check(args.kind,args.file.read_text(encoding='utf-8-sig'))
    except (OSError,UnicodeError) as exc: result={'status':'unresolved','reason':str(exc)}
    print(result); return 0 if result['status']=='subset-present' else 1

if __name__=='__main__': sys.exit(main())
